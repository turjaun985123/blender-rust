// Rust port of the RNA definitions and accessors in the original file.
// Property and enum tables below carry the identifiers, labels, ranges,
// defaults, SDNA bindings and callback names declared upstream; the
// hand-written section implements the accessor behaviour over local
// stand-in data types (the real RNA runtime, depsgraph and Python
// layers are named in STATUS where they are not reproduced).

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_particle.cc";
pub const ORIGINAL_LINES: u32 = 3971;
pub const STATUS: &str = "written-partial: all 10 structs, 26 enum tables, settings frame/timestep/hair-length/line-length/path-time accessors, recalc update effects, type/physics change allocation, curve-enable updates, material/type/from/dist/draw/render item filters, target and dupliweight active-index/name logic, system name/vgroup-slot/edited/multiple-cache logic, hair-key object-space get/set and uv_on_emitter face selection ported; omissions: locating hair keys/targets/settings inside a real Main and evaluated meshes (transform context is an input), UV interpolation on the evaluated mesh, boid/SPH/cloth default-data construction (modelled as effects), group-weight synchronisation, depsgraph tagging/notifiers (returned as ParticleUpdate effects), RNA runtime registration and Python binding";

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


/// Enum item table `part_from_items` (3 items).
pub const PART_FROM_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_FROM_VERT", identifier: "VERT", icon: "0", name: "Vertices", description: "" },
    EnumItem { value: 1, value_expr: "PART_FROM_FACE", identifier: "FACE", icon: "0", name: "Faces", description: "" },
    EnumItem { value: 2, value_expr: "PART_FROM_VOLUME", identifier: "VOLUME", icon: "0", name: "Volume", description: "" },
];

/// Enum item table `part_reactor_from_items` (3 items).
pub const PART_REACTOR_FROM_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_FROM_VERT", identifier: "VERT", icon: "0", name: "Vertices", description: "" },
    EnumItem { value: 1, value_expr: "PART_FROM_FACE", identifier: "FACE", icon: "0", name: "Faces", description: "" },
    EnumItem { value: 2, value_expr: "PART_FROM_VOLUME", identifier: "VOLUME", icon: "0", name: "Volume", description: "" },
];

/// Enum item table `part_dist_items` (3 items).
pub const PART_DIST_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_DISTR_JIT", identifier: "JIT", icon: "0", name: "Jittered", description: "" },
    EnumItem { value: 1, value_expr: "PART_DISTR_RAND", identifier: "RAND", icon: "0", name: "Random", description: "" },
    EnumItem { value: 2, value_expr: "PART_DISTR_GRID", identifier: "GRID", icon: "0", name: "Grid", description: "" },
];

/// Enum item table `part_hair_dist_items` (2 items).
pub const PART_HAIR_DIST_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_DISTR_JIT", identifier: "JIT", icon: "0", name: "Jittered", description: "" },
    EnumItem { value: 1, value_expr: "PART_DISTR_RAND", identifier: "RAND", icon: "0", name: "Random", description: "" },
];

/// Enum item table `part_draw_as_items` (6 items).
pub const PART_DRAW_AS_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_DRAW_NOT", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 10, value_expr: "PART_DRAW_REND", identifier: "RENDER", icon: "0", name: "Rendered", description: "" },
    EnumItem { value: 1, value_expr: "PART_DRAW_DOT", identifier: "DOT", icon: "0", name: "Point", description: "" },
    EnumItem { value: 2, value_expr: "PART_DRAW_CIRC", identifier: "CIRC", icon: "0", name: "Circle", description: "" },
    EnumItem { value: 3, value_expr: "PART_DRAW_CROSS", identifier: "CROSS", icon: "0", name: "Cross", description: "" },
    EnumItem { value: 4, value_expr: "PART_DRAW_AXIS", identifier: "AXIS", icon: "0", name: "Axis", description: "" },
];

/// Enum item table `part_hair_draw_as_items` (3 items).
pub const PART_HAIR_DRAW_AS_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_DRAW_NOT", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 10, value_expr: "PART_DRAW_REND", identifier: "RENDER", icon: "0", name: "Rendered", description: "" },
    EnumItem { value: 6, value_expr: "PART_DRAW_PATH", identifier: "PATH", icon: "0", name: "Path", description: "" },
];

/// Enum item table `part_ren_as_items` (6 items).
pub const PART_REN_AS_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_DRAW_NOT", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "PART_DRAW_HALO", identifier: "HALO", icon: "0", name: "Halo", description: "" },
    EnumItem { value: 5, value_expr: "PART_DRAW_LINE", identifier: "LINE", icon: "0", name: "Line", description: "" },
    EnumItem { value: 6, value_expr: "PART_DRAW_PATH", identifier: "PATH", icon: "0", name: "Path", description: "" },
    EnumItem { value: 7, value_expr: "PART_DRAW_OB", identifier: "OBJECT", icon: "0", name: "Object", description: "" },
    EnumItem { value: 8, value_expr: "PART_DRAW_GR", identifier: "COLLECTION", icon: "0", name: "Collection", description: "" },
];

/// Enum item table `part_hair_ren_as_items` (4 items).
pub const PART_HAIR_REN_AS_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_DRAW_NOT", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 6, value_expr: "PART_DRAW_PATH", identifier: "PATH", icon: "0", name: "Path", description: "" },
    EnumItem { value: 7, value_expr: "PART_DRAW_OB", identifier: "OBJECT", icon: "0", name: "Object", description: "" },
    EnumItem { value: 8, value_expr: "PART_DRAW_GR", identifier: "COLLECTION", icon: "0", name: "Collection", description: "" },
];

/// Enum item table `part_type_items` (2 items).
pub const PART_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_EMITTER", identifier: "EMITTER", icon: "0", name: "Emitter", description: "" },
    EnumItem { value: 2, value_expr: "PART_HAIR", identifier: "HAIR", icon: "0", name: "Hair", description: "" },
];

/// Enum item table `part_fluid_type_items` (10 items).
pub const PART_FLUID_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 3, value_expr: "PART_FLUID", identifier: "FLUID", icon: "0", name: "Fluid", description: "" },
    EnumItem { value: 4, value_expr: "PART_FLUID_FLIP", identifier: "FLIP", icon: "0", name: "Liquid", description: "" },
    EnumItem { value: 5, value_expr: "PART_FLUID_SPRAY", identifier: "SPRAY", icon: "0", name: "Spray", description: "" },
    EnumItem { value: 6, value_expr: "PART_FLUID_BUBBLE", identifier: "BUBBLE", icon: "0", name: "Bubble", description: "" },
    EnumItem { value: 7, value_expr: "PART_FLUID_FOAM", identifier: "FOAM", icon: "0", name: "Foam", description: "" },
    EnumItem { value: 8, value_expr: "PART_FLUID_TRACER", identifier: "TRACER", icon: "0", name: "Tracer", description: "" },
    EnumItem { value: 9, value_expr: "PART_FLUID_SPRAYFOAM", identifier: "SPRAYFOAM", icon: "0", name: "Spray-Foam", description: "" },
    EnumItem { value: 10, value_expr: "PART_FLUID_SPRAYBUBBLE", identifier: "SPRAYBUBBLE", icon: "0", name: "Spray-Bubble", description: "" },
    EnumItem { value: 11, value_expr: "PART_FLUID_FOAMBUBBLE", identifier: "FOAMBUBBLE", icon: "0", name: "Foam-Bubble", description: "" },
    EnumItem { value: 12, value_expr: "PART_FLUID_SPRAYFOAMBUBBLE", identifier: "SPRAYFOAMBUBBLE", icon: "0", name: "Spray-Foam-Bubble", description: "" },
];

/// Enum item table `alive_items` (4 items).
pub const ALIVE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "PARS_DEAD", identifier: "DEAD", icon: "0", name: "Dead", description: "" },
    EnumItem { value: 2, value_expr: "PARS_UNBORN", identifier: "UNBORN", icon: "0", name: "Unborn", description: "" },
    EnumItem { value: 3, value_expr: "PARS_ALIVE", identifier: "ALIVE", icon: "0", name: "Alive", description: "" },
    EnumItem { value: 4, value_expr: "PARS_DYING", identifier: "DYING", icon: "0", name: "Dying", description: "" },
];

/// Enum item table `sph_solver_items` (2 items).
pub const SPH_SOLVER_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "SPH_SOLVER_DDR", identifier: "DDR", icon: "0", name: "Double-Density", description: "An artistic solver with strong surface tension effects (original)" },
    EnumItem { value: 1, value_expr: "SPH_SOLVER_CLASSICAL", identifier: "CLASSICAL", icon: "0", name: "Classical", description: "A more physically-accurate solver" },
];

/// Enum item table `texco_items` (5 items).
pub const TEXCO_ITEMS: &[EnumItem] = &[
    EnumItem { value: 8, value_expr: "TEXCO_GLOB", identifier: "GLOBAL", icon: "0", name: "Global", description: "Use global coordinates for the texture coordinates" },
    EnumItem { value: 32, value_expr: "TEXCO_OBJECT", identifier: "OBJECT", icon: "0", name: "Object", description: "Use linked object's coordinates for texture coordinates" },
    EnumItem { value: 16, value_expr: "TEXCO_UV", identifier: "UV", icon: "0", name: "UV", description: "Use UV coordinates for texture coordinates" },
    EnumItem { value: 1, value_expr: "TEXCO_ORCO", identifier: "ORCO", icon: "0", name: "Generated", description: "Use the original undeformed coordinates of the object" },
    EnumItem { value: 8192, value_expr: "TEXCO_STRAND", identifier: "STRAND", icon: "0", name: "Strand / Particle", description: "Use normalized strand texture coordinate (1D) or particle age (X) and trail position (Y)" },
];

/// Enum item table `prop_mapping_items` (4 items).
pub const PROP_MAPPING_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "MTEX_FLAT", identifier: "FLAT", icon: "0", name: "Flat", description: "Map X and Y coordinates directly" },
    EnumItem { value: 1, value_expr: "MTEX_CUBE", identifier: "CUBE", icon: "0", name: "Cube", description: "Map using the normal vector" },
    EnumItem { value: 2, value_expr: "MTEX_TUBE", identifier: "TUBE", icon: "0", name: "Tube", description: "Map with Z as central axis" },
    EnumItem { value: 3, value_expr: "MTEX_SPHERE", identifier: "SPHERE", icon: "0", name: "Sphere", description: "Map with Z as central axis" },
];

/// Enum item table `prop_x_mapping_items` (4 items).
pub const PROP_X_MAPPING_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "1", identifier: "X", icon: "0", name: "X", description: "" },
    EnumItem { value: 2, value_expr: "2", identifier: "Y", icon: "0", name: "Y", description: "" },
    EnumItem { value: 3, value_expr: "3", identifier: "Z", icon: "0", name: "Z", description: "" },
];

/// Enum item table `prop_y_mapping_items` (4 items).
pub const PROP_Y_MAPPING_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "1", identifier: "X", icon: "0", name: "X", description: "" },
    EnumItem { value: 2, value_expr: "2", identifier: "Y", icon: "0", name: "Y", description: "" },
    EnumItem { value: 3, value_expr: "3", identifier: "Z", icon: "0", name: "Z", description: "" },
];

/// Enum item table `prop_z_mapping_items` (4 items).
pub const PROP_Z_MAPPING_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "1", identifier: "X", icon: "0", name: "X", description: "" },
    EnumItem { value: 2, value_expr: "2", identifier: "Y", icon: "0", name: "Y", description: "" },
    EnumItem { value: 3, value_expr: "3", identifier: "Z", icon: "0", name: "Z", description: "" },
];

/// Enum item table `phys_type_items` (5 items).
pub const PHYS_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_PHYS_NO", identifier: "NO", icon: "0", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "PART_PHYS_NEWTON", identifier: "NEWTON", icon: "0", name: "Newtonian", description: "" },
    EnumItem { value: 2, value_expr: "PART_PHYS_KEYED", identifier: "KEYED", icon: "0", name: "Keyed", description: "" },
    EnumItem { value: 3, value_expr: "PART_PHYS_BOIDS", identifier: "BOIDS", icon: "0", name: "Boids", description: "" },
    EnumItem { value: 4, value_expr: "PART_PHYS_FLUID", identifier: "FLUID", icon: "0", name: "Fluid", description: "" },
];

/// Enum item table `rot_mode_items` (10 items).
pub const ROT_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "PART_ROT_NOR", identifier: "NOR", icon: "0", name: "Normal", description: "" },
    EnumItem { value: 9, value_expr: "PART_ROT_NOR_TAN", identifier: "NOR_TAN", icon: "0", name: "Normal-Tangent", description: "" },
    EnumItem { value: 2, value_expr: "PART_ROT_VEL", identifier: "VEL", icon: "0", name: "Velocity / Hair", description: "" },
    EnumItem { value: 3, value_expr: "PART_ROT_GLOB_X", identifier: "GLOB_X", icon: "0", name: "Global X", description: "" },
    EnumItem { value: 4, value_expr: "PART_ROT_GLOB_Y", identifier: "GLOB_Y", icon: "0", name: "Global Y", description: "" },
    EnumItem { value: 5, value_expr: "PART_ROT_GLOB_Z", identifier: "GLOB_Z", icon: "0", name: "Global Z", description: "" },
    EnumItem { value: 6, value_expr: "PART_ROT_OB_X", identifier: "OB_X", icon: "0", name: "Object X", description: "" },
    EnumItem { value: 7, value_expr: "PART_ROT_OB_Y", identifier: "OB_Y", icon: "0", name: "Object Y", description: "" },
    EnumItem { value: 8, value_expr: "PART_ROT_OB_Z", identifier: "OB_Z", icon: "0", name: "Object Z", description: "" },
];

/// Enum item table `ave_mode_items` (8 items).
pub const AVE_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "PART_AVE_VELOCITY", identifier: "VELOCITY", icon: "0", name: "Velocity", description: "" },
    EnumItem { value: 3, value_expr: "PART_AVE_HORIZONTAL", identifier: "HORIZONTAL", icon: "0", name: "Horizontal", description: "" },
    EnumItem { value: 4, value_expr: "PART_AVE_VERTICAL", identifier: "VERTICAL", icon: "0", name: "Vertical", description: "" },
    EnumItem { value: 5, value_expr: "PART_AVE_GLOBAL_X", identifier: "GLOBAL_X", icon: "0", name: "Global X", description: "" },
    EnumItem { value: 6, value_expr: "PART_AVE_GLOBAL_Y", identifier: "GLOBAL_Y", icon: "0", name: "Global Y", description: "" },
    EnumItem { value: 7, value_expr: "PART_AVE_GLOBAL_Z", identifier: "GLOBAL_Z", icon: "0", name: "Global Z", description: "" },
    EnumItem { value: 2, value_expr: "PART_AVE_RAND", identifier: "RAND", icon: "0", name: "Random", description: "" },
];

/// Enum item table `react_event_items` (3 items).
pub const REACT_EVENT_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_EVENT_DEATH", identifier: "DEATH", icon: "0", name: "Death", description: "" },
    EnumItem { value: 1, value_expr: "PART_EVENT_COLLIDE", identifier: "COLLIDE", icon: "0", name: "Collision", description: "" },
    EnumItem { value: 2, value_expr: "PART_EVENT_NEAR", identifier: "NEAR", icon: "0", name: "Proximity", description: "" },
];

/// Enum item table `child_type_items` (3 items).
pub const CHILD_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "PART_CHILD_PARTICLES", identifier: "SIMPLE", icon: "0", name: "Simple", description: "" },
    EnumItem { value: 2, value_expr: "PART_CHILD_FACES", identifier: "INTERPOLATED", icon: "0", name: "Interpolated", description: "" },
];

/// Enum item table `integrator_type_items` (4 items).
pub const INTEGRATOR_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_INT_EULER", identifier: "EULER", icon: "0", name: "Euler", description: "" },
    EnumItem { value: 3, value_expr: "PART_INT_VERLET", identifier: "VERLET", icon: "0", name: "Verlet", description: "" },
    EnumItem { value: 1, value_expr: "PART_INT_MIDPOINT", identifier: "MIDPOINT", icon: "0", name: "Midpoint", description: "" },
    EnumItem { value: 2, value_expr: "PART_INT_RK4", identifier: "RK4", icon: "0", name: "RK4", description: "" },
];

/// Enum item table `kink_type_items` (6 items).
pub const KINK_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_KINK_NO", identifier: "NO", icon: "0", name: "Nothing", description: "" },
    EnumItem { value: 1, value_expr: "PART_KINK_CURL", identifier: "CURL", icon: "0", name: "Curl", description: "" },
    EnumItem { value: 2, value_expr: "PART_KINK_RADIAL", identifier: "RADIAL", icon: "0", name: "Radial", description: "" },
    EnumItem { value: 3, value_expr: "PART_KINK_WAVE", identifier: "WAVE", icon: "0", name: "Wave", description: "" },
    EnumItem { value: 4, value_expr: "PART_KINK_BRAID", identifier: "BRAID", icon: "0", name: "Braid", description: "" },
    EnumItem { value: 5, value_expr: "PART_KINK_SPIRAL", identifier: "SPIRAL", icon: "0", name: "Spiral", description: "" },
];

/// Enum item table `draw_col_items` (4 items).
pub const DRAW_COL_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, value_expr: "PART_DRAW_COL_NONE", identifier: "NONE", icon: "0", name: "None", description: "" },
    EnumItem { value: 1, value_expr: "PART_DRAW_COL_MAT", identifier: "MATERIAL", icon: "0", name: "Material", description: "" },
    EnumItem { value: 2, value_expr: "PART_DRAW_COL_VEL", identifier: "VELOCITY", icon: "0", name: "Velocity", description: "" },
    EnumItem { value: 3, value_expr: "PART_DRAW_COL_ACC", identifier: "ACCELERATION", icon: "0", name: "Acceleration", description: "" },
];

/// Enum item table `mode_items` (3 items).
pub const MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 1, value_expr: "PTARGET_MODE_FRIEND", identifier: "FRIEND", icon: "0", name: "Friend", description: "" },
    EnumItem { value: 0, value_expr: "PTARGET_MODE_NEUTRAL", identifier: "NEUTRAL", icon: "0", name: "Neutral", description: "" },
    EnumItem { value: 2, value_expr: "PTARGET_MODE_ENEMY", identifier: "ENEMY", icon: "0", name: "Enemy", description: "" },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "ParticleTarget", parent: None, sdna: None, label: Some("Particle Target"), description: Some("Target particle system"), icon: None,
        extra: &["label(\"Particle Target\")", "description(\"Target particle system\")"],
        properties: &[
            PropDef { identifier: "name", kind: "string", subtype: None, label: Some("Name"), description: Some("Particle target name"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_ParticleTarget_name_get\", \"rna_ParticleTarget_name_length\""), items: None, struct_type: None, lib_overridable: None, extra: &["funcs(\"rna_ParticleTarget_name_get\", \"rna_ParticleTarget_name_length\")", "label(\"Name\")", "description(\"Particle target name\")", "editable(false)", "name_property()"] },
            PropDef { identifier: "object", kind: "pointer", subtype: None, label: Some("Target Object"), description: Some("The object that has the target particle system (empty if same object)"), sdna: Some("ob"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_target_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"ob\")", "editable()", "overridable_library()", "label(\"Target Object\")", "description(\"The object that has the target particle system (empty if same object)\")", "update(\"rna_Particle_target_reset\")"] },
            PropDef { identifier: "system", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Target Particle System"), description: Some("The index of particle system on the target object"), sdna: Some("psys"), sdna_flag: None, range: Some((1.0, 2147483647.0)), range_raw: Some("1, INT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_target_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"psys\")", "range(1, INT_MAX)", "label(\"Target Particle System\")", "description(\"The index of particle system on the target object\")", "update(\"rna_Particle_target_reset\")"] },
            PropDef { identifier: "time", kind: "float", subtype: Some("PROP_TIME"), label: Some("Time"), description: None, sdna: Some("time"), sdna_flag: None, range: Some((0.0, 1048574.0)), range_raw: Some("0.0, MAXFRAMEF"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_target_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"time\")", "range(0.0, MAXFRAMEF)", "label(\"Time\")", "update(\"rna_Particle_target_redo\")"] },
            PropDef { identifier: "duration", kind: "float", subtype: None, label: Some("Duration"), description: None, sdna: Some("duration"), sdna_flag: None, range: Some((0.0, 1048574.0)), range_raw: Some("0.0, MAXFRAMEF"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_target_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"duration\")", "range(0.0, MAXFRAMEF)", "label(\"Duration\")", "update(\"rna_Particle_target_redo\")"] },
            PropDef { identifier: "is_valid", kind: "bool", subtype: None, label: Some("Valid"), description: Some("Keyed particles target is valid"), sdna: Some("flag"), sdna_flag: Some("PTARGET_VALID"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", PTARGET_VALID)", "animatable(false)", "label(\"Valid\")", "description(\"Keyed particles target is valid\")"] },
            PropDef { identifier: "alliance", kind: "enum", subtype: None, label: Some("Mode"), description: None, sdna: Some("mode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_target_reset\""), funcs: None, items: Some("mode_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"mode\")", "items(mode_items)", "animatable(false)", "label(\"Mode\")", "update(\"rna_Particle_target_reset\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "SPHFluidSettings", parent: None, sdna: None, label: Some("SPH Fluid Settings"), description: Some("Settings for particle fluids physics"), icon: None,
        extra: &["path_func(\"rna_SPHFluidSettings_path\")", "label(\"SPH Fluid Settings\")", "description(\"Settings for particle fluids physics\")"],
        properties: &[
            PropDef { identifier: "solver", kind: "enum", subtype: None, label: Some("SPH Solver"), description: Some("The code used to calculate internal forces on particles"), sdna: Some("solver"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: Some("sph_solver_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"solver\")", "animatable(false)", "items(sph_solver_items)", "label(\"SPH Solver\")", "description(\"The code used to calculate internal forces on particles\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "spring_force", kind: "float", subtype: None, label: Some("Spring Force"), description: Some("Spring force"), sdna: Some("spring_k"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: Some((0.0, 10.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"spring_k\")", "range(0.0f, 100.0f)", "soft_range(0.0f, 10.0f)", "step(1)", "label(\"Spring Force\")", "description(\"Spring force\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "fluid_radius", kind: "float", subtype: None, label: Some("Interaction Radius"), description: Some("Fluid interaction radius"), sdna: Some("radius"), sdna_flag: None, range: Some((0.0, 20.0)), range_raw: Some("0.0f, 20.0f"), soft_range: Some((0.0, 2.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"radius\")", "range(0.0f, 20.0f)", "soft_range(0.0f, 2.0f)", "step(1)", "label(\"Interaction Radius\")", "description(\"Fluid interaction radius\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "rest_length", kind: "float", subtype: None, label: Some("Rest Length"), description: Some("Spring rest length (factor of particle radius)"), sdna: None, sdna_flag: None, range: Some((0.0, 2.0)), range_raw: Some("0.0f, 2.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0f, 2.0f)", "label(\"Rest Length\")", "description(\"Spring rest length (factor of particle radius)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_viscoelastic_springs", kind: "bool", subtype: None, label: Some("Viscoelastic Springs"), description: Some("Use viscoelastic springs instead of Hooke's springs"), sdna: Some("flag"), sdna_flag: Some("SPH_VISCOELASTIC_SPRINGS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", SPH_VISCOELASTIC_SPRINGS)", "label(\"Viscoelastic Springs\")", "description(\"Use viscoelastic springs instead of Hooke's springs\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_initial_rest_length", kind: "bool", subtype: None, label: Some("Initial Rest Length"), description: Some("Use the initial length as spring rest length instead of 2 * particle size"), sdna: Some("flag"), sdna_flag: Some("SPH_CURRENT_REST_LENGTH"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", SPH_CURRENT_REST_LENGTH)", "label(\"Initial Rest Length\")", "description(\"Use the initial length as spring rest length instead of 2 * particle size\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "plasticity", kind: "float", subtype: None, label: Some("Plasticity"), description: Some("How much the spring rest length can change after the elastic limit is crossed"), sdna: Some("plasticity_constant"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"plasticity_constant\")", "range(0.0f, 100.0f)", "label(\"Plasticity\")", "description(\"How much the spring rest length can change after the elastic limit is crossed\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "yield_ratio", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Elastic Limit"), description: Some("How much the spring has to be stretched/compressed in order to change its rest length"), sdna: Some("yield_ratio"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"yield_ratio\")", "range(0.0f, 1.0f)", "label(\"Elastic Limit\")", "description(\"How much the spring has to be stretched/compressed in order to change its rest length\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "spring_frames", kind: "int", subtype: None, label: Some("Spring Frames"), description: Some("Create springs for this number of frames since particles birth (0 is always)"), sdna: None, sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0f, 100.0f)", "label(\"Spring Frames\")", "description(\"Create springs for this number of frames since particles birth (0 is always)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "linear_viscosity", kind: "float", subtype: None, label: Some("Viscosity"), description: Some("Linear viscosity"), sdna: Some("viscosity_omega"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: Some((0.0, 10.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"viscosity_omega\")", "range(0.0f, 100.0f)", "soft_range(0.0f, 10.0f)", "step(1)", "label(\"Viscosity\")", "description(\"Linear viscosity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "stiff_viscosity", kind: "float", subtype: None, label: Some("Stiff Viscosity"), description: Some("Creates viscosity for expanding fluid"), sdna: Some("viscosity_beta"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: Some((0.0, 2.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"viscosity_beta\")", "range(0.0f, 100.0f)", "soft_range(0.0f, 2.0f)", "step(1)", "label(\"Stiff Viscosity\")", "description(\"Creates viscosity for expanding fluid\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "stiffness", kind: "float", subtype: None, label: Some("Stiffness"), description: Some("How incompressible the fluid is (speed of sound)"), sdna: Some("stiffness_k"), sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0.0f, 1000.0f"), soft_range: Some((0.0, 10.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"stiffness_k\")", "range(0.0f, 1000.0f)", "soft_range(0.0f, 10.0f)", "step(1)", "label(\"Stiffness\")", "description(\"How incompressible the fluid is (speed of sound)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "repulsion", kind: "float", subtype: None, label: Some("Repulsion Factor"), description: Some("How strongly the fluid tries to keep from clustering (factor of stiffness)"), sdna: Some("stiffness_knear"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: Some((0.0, 2.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"stiffness_knear\")", "range(0.0f, 100.0f)", "soft_range(0.0f, 2.0f)", "step(1)", "label(\"Repulsion Factor\")", "description(\"How strongly the fluid tries to keep from clustering (factor of stiffness)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "rest_density", kind: "float", subtype: None, label: Some("Rest Density"), description: Some("Fluid rest density"), sdna: Some("rest_density"), sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0.0f, 10000.0f"), soft_range: Some((0.0, 2.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"rest_density\")", "range(0.0f, 10000.0f)", "soft_range(0.0f, 2.0f)", "step(1)", "label(\"Rest Density\")", "description(\"Fluid rest density\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "buoyancy", kind: "float", subtype: None, label: Some("Buoyancy"), description: Some("Artificial buoyancy force in negative gravity direction based on pressure differences inside the fluid"), sdna: Some("buoyancy"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: Some((0.0, 1.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"buoyancy\")", "range(0.0f, 10.0f)", "soft_range(0.0f, 1.0f)", "step(1)", "label(\"Buoyancy\")", "description(\"Artificial buoyancy force in negative gravity direction based on pressure \" \"differences inside the fluid\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_factor_repulsion", kind: "bool", subtype: None, label: Some("Factor Repulsion"), description: Some("Repulsion is a factor of stiffness"), sdna: Some("flag"), sdna_flag: Some("SPH_FAC_REPULSION"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", SPH_FAC_REPULSION)", "label(\"Factor Repulsion\")", "description(\"Repulsion is a factor of stiffness\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_factor_density", kind: "bool", subtype: None, label: Some("Factor Density"), description: Some("Density is calculated as a factor of default density (depends on particle size)"), sdna: Some("flag"), sdna_flag: Some("SPH_FAC_DENSITY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", SPH_FAC_DENSITY)", "label(\"Factor Density\")", "description(\"Density is calculated as a factor of default density (depends on particle size)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_factor_radius", kind: "bool", subtype: None, label: Some("Factor Radius"), description: Some("Interaction radius is a factor of 4 * particle size"), sdna: Some("flag"), sdna_flag: Some("SPH_FAC_RADIUS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", SPH_FAC_RADIUS)", "label(\"Factor Radius\")", "description(\"Interaction radius is a factor of 4 * particle size\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_factor_stiff_viscosity", kind: "bool", subtype: None, label: Some("Factor Stiff Viscosity"), description: Some("Stiff viscosity is a factor of normal viscosity"), sdna: Some("flag"), sdna_flag: Some("SPH_FAC_VISCOSITY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", SPH_FAC_VISCOSITY)", "label(\"Factor Stiff Viscosity\")", "description(\"Stiff viscosity is a factor of normal viscosity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_factor_rest_length", kind: "bool", subtype: None, label: Some("Factor Rest Length"), description: Some("Spring rest length is a factor of 2 * particle size"), sdna: Some("flag"), sdna_flag: Some("SPH_FAC_REST_LENGTH"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"flag\", SPH_FAC_REST_LENGTH)", "label(\"Factor Rest Length\")", "description(\"Spring rest length is a factor of 2 * particle size\")", "update(\"rna_Particle_reset\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ParticleHairKey", parent: None, sdna: Some("HairKey"), label: Some("Particle Hair Key"), description: Some("Particle key for hair particle system"), icon: None,
        extra: &["sdna(\"HairKey\")", "label(\"Particle Hair Key\")", "description(\"Particle key for hair particle system\")"],
        properties: &[
            PropDef { identifier: "time", kind: "float", subtype: Some("PROP_UNSIGNED"), label: Some("Time"), description: Some("Relative time of key over hair length"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Time\")", "description(\"Relative time of key over hair length\")"] },
            PropDef { identifier: "weight", kind: "float", subtype: Some("PROP_UNSIGNED"), label: Some("Weight"), description: Some("Weight for cloth simulation"), sdna: None, sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0, 1.0"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0.0, 1.0)", "label(\"Weight\")", "description(\"Weight for cloth simulation\")"] },
            PropDef { identifier: "co", kind: "float_array", subtype: Some("3"), label: Some("Location (Object Space)"), description: Some("Location of the hair key in object space"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_ParticleHairKey_location_object_get\", \"rna_ParticleHairKey_location_object_set\""), items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_TRANSLATION)", "label(\"Location (Object Space)\")", "description(\"Location of the hair key in object space\")", "funcs(\"rna_ParticleHairKey_location_object_get\", \"rna_ParticleHairKey_location_object_set\")"] },
            PropDef { identifier: "co_local", kind: "float_array", subtype: Some("3"), label: Some("Location"), description: Some("Location of the hair key in its local coordinate system, relative to the emitting face"), sdna: Some("co"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_TRANSLATION)", "sdna(\"co\")", "label(\"Location\")", "description(\"Location of the hair key in its local coordinate system, \" \"relative to the emitting face\")"] },
        ],
        functions: &[
            FuncDef { identifier: "co_object", callback: "rna_ParticleHairKey_co_object", description: Some("Obtain hairkey location with particle and modifier data"),
                extra: &["description(\"Obtain hairkey location with particle and modifier data\")"],
                params: &[
                    PropDef { identifier: "object", kind: "pointer", subtype: None, label: Some(""), description: Some("Object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Object"), lib_overridable: None, extra: &["struct_type(\"Object\")", "label(\"\")", "description(\"Object\")", "never_null()", "required()"] },
                    PropDef { identifier: "modifier", kind: "pointer", subtype: None, label: Some(""), description: Some("Particle modifier"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ParticleSystemModifier"), lib_overridable: None, extra: &["struct_type(\"ParticleSystemModifier\")", "label(\"\")", "description(\"Particle modifier\")", "never_null()", "required()"] },
                    PropDef { identifier: "particle", kind: "pointer", subtype: None, label: Some(""), description: Some("hair particle"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Particle"), lib_overridable: None, extra: &["struct_type(\"Particle\")", "label(\"\")", "description(\"hair particle\")", "never_null()", "required()"] },
                    PropDef { identifier: "co", kind: "float_array", subtype: Some("3"), label: Some("Co"), description: Some("Exported hairkey location"), sdna: None, sdna_flag: None, range: Some((-3.4028235e+38, 3.4028235e+38)), range_raw: Some("-FLT_MAX, FLT_MAX"), soft_range: Some((-10000.0, 10000.0)), step: Some(1.0), precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "label(\"Co\")", "description(\"Exported hairkey location\")", "range(-FLT_MAX, FLT_MAX)", "soft_range(-1e4, 1e4)", "step(1)", "function_output()"] },
                ] },
            FuncDef { identifier: "co_object_set", callback: "rna_ParticleHairKey_co_object_set", description: Some("Set hairkey location with particle and modifier data"),
                extra: &["use_self_id()", "description(\"Set hairkey location with particle and modifier data\")"],
                params: &[
                    PropDef { identifier: "object", kind: "pointer", subtype: None, label: Some(""), description: Some("Object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Object"), lib_overridable: None, extra: &["struct_type(\"Object\")", "label(\"\")", "description(\"Object\")", "never_null()", "required()"] },
                    PropDef { identifier: "modifier", kind: "pointer", subtype: None, label: Some(""), description: Some("Particle modifier"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ParticleSystemModifier"), lib_overridable: None, extra: &["struct_type(\"ParticleSystemModifier\")", "label(\"\")", "description(\"Particle modifier\")", "never_null()", "required()"] },
                    PropDef { identifier: "particle", kind: "pointer", subtype: None, label: Some(""), description: Some("hair particle"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Particle"), lib_overridable: None, extra: &["struct_type(\"Particle\")", "label(\"\")", "description(\"hair particle\")", "never_null()", "required()"] },
                    PropDef { identifier: "co", kind: "float_array", subtype: Some("3"), label: Some("Co"), description: Some("Specified hairkey location"), sdna: None, sdna_flag: None, range: Some((-3.4028235e+38, 3.4028235e+38)), range_raw: Some("-FLT_MAX, FLT_MAX"), soft_range: Some((-10000.0, 10000.0)), step: Some(1.0), precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "label(\"Co\")", "description(\"Specified hairkey location\")", "range(-FLT_MAX, FLT_MAX)", "soft_range(-1e4, 1e4)", "step(1)", "required()"] },
                ] },
        ],
    },
    StructDef {
        name: "ParticleKey", parent: None, sdna: None, label: Some("Particle Key"), description: Some("Key location for a particle over time"), icon: None,
        extra: &["label(\"Particle Key\")", "description(\"Key location for a particle over time\")"],
        properties: &[
            PropDef { identifier: "location", kind: "float_array", subtype: Some("3"), label: Some("Location"), description: Some("Key location"), sdna: Some("co"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_TRANSLATION)", "sdna(\"co\")", "label(\"Location\")", "description(\"Key location\")"] },
            PropDef { identifier: "velocity", kind: "float_array", subtype: Some("3"), label: Some("Velocity"), description: Some("Key velocity"), sdna: Some("vel"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_VELOCITY)", "sdna(\"vel\")", "label(\"Velocity\")", "description(\"Key velocity\")"] },
            PropDef { identifier: "rotation", kind: "float_array", subtype: Some("4"), label: Some("Rotation"), description: Some("Key rotation quaternion"), sdna: Some("rot"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_QUATERNION)", "sdna(\"rot\")", "label(\"Rotation\")", "description(\"Key rotation quaternion\")"] },
            PropDef { identifier: "angular_velocity", kind: "float_array", subtype: Some("3"), label: Some("Angular Velocity"), description: Some("Key angular velocity"), sdna: Some("ave"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_VELOCITY)", "sdna(\"ave\")", "label(\"Angular Velocity\")", "description(\"Key angular velocity\")"] },
            PropDef { identifier: "time", kind: "float", subtype: Some("PROP_UNSIGNED"), label: Some("Time"), description: Some("Time of key over the simulation"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Time\")", "description(\"Time of key over the simulation\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ChildParticle", parent: None, sdna: None, label: Some("Child Particle"), description: Some("Child particle interpolated from simulated or edited particles"), icon: None,
        extra: &["label(\"Child Particle\")", "description(\"Child particle interpolated from simulated or edited particles\")"],
        properties: &[
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "Particle", parent: None, sdna: Some("ParticleData"), label: Some("Particle"), description: Some("Particle in a particle system"), icon: None,
        extra: &["sdna(\"ParticleData\")", "label(\"Particle\")", "description(\"Particle in a particle system\")"],
        properties: &[
            PropDef { identifier: "location", kind: "float_array", subtype: Some("3"), label: Some("Particle Location"), description: None, sdna: Some("state.co"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_TRANSLATION)", "sdna(\"state.co\")", "label(\"Particle Location\")"] },
            PropDef { identifier: "velocity", kind: "float_array", subtype: Some("3"), label: Some("Particle Velocity"), description: None, sdna: Some("state.vel"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_VELOCITY)", "sdna(\"state.vel\")", "label(\"Particle Velocity\")"] },
            PropDef { identifier: "angular_velocity", kind: "float_array", subtype: Some("3"), label: Some("Angular Velocity"), description: None, sdna: Some("state.ave"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_VELOCITY)", "sdna(\"state.ave\")", "label(\"Angular Velocity\")"] },
            PropDef { identifier: "rotation", kind: "float_array", subtype: Some("4"), label: Some("Rotation"), description: None, sdna: Some("state.rot"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_QUATERNION)", "sdna(\"state.rot\")", "label(\"Rotation\")"] },
            PropDef { identifier: "prev_location", kind: "float_array", subtype: Some("3"), label: Some("Previous Particle Location"), description: None, sdna: Some("prev_state.co"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_TRANSLATION)", "sdna(\"prev_state.co\")", "label(\"Previous Particle Location\")"] },
            PropDef { identifier: "prev_velocity", kind: "float_array", subtype: Some("3"), label: Some("Previous Particle Velocity"), description: None, sdna: Some("prev_state.vel"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_VELOCITY)", "sdna(\"prev_state.vel\")", "label(\"Previous Particle Velocity\")"] },
            PropDef { identifier: "prev_angular_velocity", kind: "float_array", subtype: Some("3"), label: Some("Previous Angular Velocity"), description: None, sdna: Some("prev_state.ave"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_VELOCITY)", "sdna(\"prev_state.ave\")", "label(\"Previous Angular Velocity\")"] },
            PropDef { identifier: "prev_rotation", kind: "float_array", subtype: Some("4"), label: Some("Previous Rotation"), description: None, sdna: Some("prev_state.rot"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_QUATERNION)", "sdna(\"prev_state.rot\")", "label(\"Previous Rotation\")"] },
            PropDef { identifier: "hair_keys", kind: "collection", subtype: None, label: Some("Hair"), description: None, sdna: Some("hair"), sdna_flag: Some("\"totkey\""), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ParticleHairKey"), lib_overridable: None, extra: &["sdna(\"hair\", \"totkey\")", "struct_type(\"ParticleHairKey\")", "label(\"Hair\")"] },
            PropDef { identifier: "particle_keys", kind: "collection", subtype: None, label: Some("Keyed States"), description: None, sdna: Some("keys"), sdna_flag: Some("\"totkey\""), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ParticleKey"), lib_overridable: None, extra: &["sdna(\"keys\", \"totkey\")", "struct_type(\"ParticleKey\")", "label(\"Keyed States\")"] },
            PropDef { identifier: "birth_time", kind: "float", subtype: Some("PROP_TIME"), label: Some("Birth Time"), description: None, sdna: Some("time"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"time\")", "label(\"Birth Time\")"] },
            PropDef { identifier: "lifetime", kind: "float", subtype: Some("PROP_TIME"), label: Some("Lifetime"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Lifetime\")"] },
            PropDef { identifier: "die_time", kind: "float", subtype: Some("PROP_TIME"), label: Some("Die Time"), description: None, sdna: Some("dietime"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna(\"dietime\")", "label(\"Die Time\")"] },
            PropDef { identifier: "size", kind: "float", subtype: None, label: Some("Size"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Size\")"] },
            PropDef { identifier: "is_exist", kind: "bool", subtype: None, label: Some("Exists"), description: None, sdna: Some("flag"), sdna_flag: Some("PARS_UNEXIST [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna_negative(\"flag\", PARS_UNEXIST)", "editable(false)", "label(\"Exists\")"] },
            PropDef { identifier: "is_visible", kind: "bool", subtype: None, label: Some("Visible"), description: None, sdna: Some("flag"), sdna_flag: Some("PARS_NO_DISP [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["sdna_negative(\"flag\", PARS_NO_DISP)", "editable(false)", "label(\"Visible\")"] },
            PropDef { identifier: "alive_state", kind: "enum", subtype: None, label: Some("Alive State"), description: None, sdna: Some("alive"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: Some("alive_items"), struct_type: None, lib_overridable: None, extra: &["sdna(\"alive\")", "items(alive_items)", "label(\"Alive State\")"] },
        ],
        functions: &[
            FuncDef { identifier: "uv_on_emitter", callback: "rna_Particle_uv_on_emitter", description: Some("Obtain UV coordinates for a particle on an evaluated mesh."),
                extra: &["description(\"Obtain UV coordinates for a particle on an evaluated mesh.\")", "use_reports()"],
                params: &[
                    PropDef { identifier: "modifier", kind: "pointer", subtype: None, label: Some(""), description: Some("Particle modifier from an evaluated object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ParticleSystemModifier"), lib_overridable: None, extra: &["struct_type(\"ParticleSystemModifier\")", "label(\"\")", "description(\"Particle modifier from an evaluated object\")", "never_null()", "required()"] },
                    PropDef { identifier: "uv", kind: "float_array", subtype: Some("2"), label: None, description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_COORDS)", "function_output()"] },
                ] },
        ],
    },
    StructDef {
        name: "ParticleDupliWeight", parent: None, sdna: Some("ParticleDupliWeight"), label: Some("Particle Instance Object Weight"), description: Some("Weight of a particle instance object in a collection"), icon: None,
        extra: &["label(\"Particle Instance Object Weight\")", "description(\"Weight of a particle instance object in a collection\")", "sdna(\"ParticleDupliWeight\")"],
        properties: &[
            PropDef { identifier: "name", kind: "string", subtype: None, label: Some("Name"), description: Some("Particle instance object name"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_ParticleDupliWeight_name_get\", \"rna_ParticleDupliWeight_name_length\""), items: None, struct_type: None, lib_overridable: None, extra: &["funcs(\"rna_ParticleDupliWeight_name_get\", \"rna_ParticleDupliWeight_name_length\")", "label(\"Name\")", "description(\"Particle instance object name\")", "editable(false)", "name_property()"] },
            PropDef { identifier: "count", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Count"), description: Some("The number of times this object is repeated with respect to other objects"), sdna: None, sdna_flag: None, range: Some((0.0, 32767.0)), range_raw: Some("0, SHRT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["range(0, SHRT_MAX)", "label(\"Count\")", "description(\"The number of times this object is repeated with respect to other objects\")", "update(\"rna_Particle_redo\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ParticleSystem", parent: None, sdna: None, label: Some("Particle System"), description: Some("Particle system in an object"), icon: Some("ICON_PARTICLE_DATA"),
        extra: &["label(\"Particle System\")", "description(\"Particle system in an object\")", "icon(ICON_PARTICLE_DATA)", "path_func(\"rna_ParticleSystem_path\")"],
        properties: &[
            PropDef { identifier: "name", kind: "string", subtype: None, label: Some("Name"), description: Some("Particle system name"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("NC_OBJECT | ND_MODIFIER | NA_RENAME"), funcs: Some("nullptr, nullptr, \"rna_ParticleSystem_name_set\""), items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Name\")", "description(\"Particle system name\")", "update(NC_OBJECT | ND_MODIFIER | NA_RENAME)", "funcs(nullptr, nullptr, \"rna_ParticleSystem_name_set\")", "name_property()"] },
            PropDef { identifier: "settings", kind: "pointer", subtype: None, label: Some("Settings"), description: Some("Particle system settings"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset_dependency\""), funcs: Some("\"rna_particle_settings_get\", \"rna_particle_settings_set\""), items: None, struct_type: Some("ParticleSettings"), lib_overridable: Some(true), extra: &["struct_type(\"ParticleSettings\")", "editable()", "never_null()", "id_refcount()", "funcs(\"rna_particle_settings_get\", \"rna_particle_settings_set\")", "label(\"Settings\")", "description(\"Particle system settings\")", "update(\"rna_Particle_reset_dependency\")"] },
            PropDef { identifier: "particles", kind: "collection", subtype: None, label: Some("Particles"), description: Some("Particles generated by the particle system"), sdna: Some("particles"), sdna_flag: Some("\"totpart\""), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Particle"), lib_overridable: Some(true), extra: &["sdna(\"particles\", \"totpart\")", "struct_type(\"Particle\")", "override_no_comparison()", "label(\"Particles\")", "description(\"Particles generated by the particle system\")"] },
            PropDef { identifier: "child_particles", kind: "collection", subtype: None, label: Some("Child Particles"), description: Some("Child particles generated by the particle system"), sdna: Some("child"), sdna_flag: Some("\"totchild\""), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ChildParticle"), lib_overridable: Some(true), extra: &["sdna(\"child\", \"totchild\")", "struct_type(\"ChildParticle\")", "override_no_comparison()", "label(\"Child Particles\")", "description(\"Child particles generated by the particle system\")"] },
            PropDef { identifier: "seed", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Seed"), description: Some("Offset in the random number table, to get a different randomized result"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Seed\")", "description(\"Offset in the random number table, to get a different randomized result\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "child_seed", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Child Seed"), description: Some("Offset in the random number table for child particles, to get a different randomized result"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["label(\"Child Seed\")", "description(\"Offset in the random number table for child particles, to get a different \" \"randomized result\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "is_global_hair", kind: "bool", subtype: None, label: Some("Global Hair"), description: Some("Hair keys are in global coordinate space"), sdna: Some("flag"), sdna_flag: Some("PSYS_GLOBAL_HAIR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PSYS_GLOBAL_HAIR)", "editable(false)", "label(\"Global Hair\")", "description(\"Hair keys are in global coordinate space\")"] },
            PropDef { identifier: "use_hair_dynamics", kind: "bool", subtype: None, label: Some("Hair Dynamics"), description: Some("Enable hair dynamics using cloth simulation"), sdna: Some("flag"), sdna_flag: Some("PSYS_HAIR_DYNAMICS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_hair_dynamics_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PSYS_HAIR_DYNAMICS)", "label(\"Hair Dynamics\")", "description(\"Enable hair dynamics using cloth simulation\")", "update(\"rna_Particle_hair_dynamics_update\")"] },
            PropDef { identifier: "cloth", kind: "pointer", subtype: None, label: Some("Cloth"), description: Some("Cloth dynamics for hair"), sdna: Some("clmd"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ClothModifier"), lib_overridable: Some(true), extra: &["sdna(\"clmd\")", "struct_type(\"ClothModifier\")", "never_null()", "editable(false)", "label(\"Cloth\")", "description(\"Cloth dynamics for hair\")"] },
            PropDef { identifier: "reactor_target_object", kind: "pointer", subtype: None, label: Some("Reactor Target Object"), description: Some("For reactor systems, the object that has the target particle system (empty if same object)"), sdna: Some("target_ob"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"target_ob\")", "editable()", "label(\"Reactor Target Object\")", "description(\"For reactor systems, the object that has the target particle system \" \"(empty if same object)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "reactor_target_particle_system", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Reactor Target Particle System"), description: Some("For reactor systems, index of particle system on the target object"), sdna: Some("target_psys"), sdna_flag: None, range: Some((1.0, 32767.0)), range_raw: Some("1, SHRT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"target_psys\")", "range(1, SHRT_MAX)", "label(\"Reactor Target Particle System\")", "description(\"For reactor systems, index of particle system on the target object\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_keyed_timing", kind: "bool", subtype: None, label: Some("Keyed Timing"), description: Some("Use key times"), sdna: Some("flag"), sdna_flag: Some("PSYS_KEYED_TIMING"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"flag\", PSYS_KEYED_TIMING)", "animatable(false)", "label(\"Keyed Timing\")", "description(\"Use key times\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "targets", kind: "collection", subtype: None, label: Some("Targets"), description: Some("Target particle systems"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ParticleTarget"), lib_overridable: Some(true), extra: &["struct_type(\"ParticleTarget\")", "label(\"Targets\")", "description(\"Target particle systems\")"] },
            PropDef { identifier: "active_particle_target", kind: "pointer", subtype: None, label: Some("Active Particle Target"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_ParticleSystem_active_particle_target_get\""), items: None, struct_type: Some("ParticleTarget"), lib_overridable: Some(true), extra: &["struct_type(\"ParticleTarget\")", "funcs(\"rna_ParticleSystem_active_particle_target_get\")", "label(\"Active Particle Target\")"] },
            PropDef { identifier: "active_particle_target_index", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Active Particle Target Index"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_ParticleSystem_active_particle_target_index_get\", \"rna_ParticleSystem_active_particle_target_index_set\", \"rna_ParticleSystem_active_particle_target_index_range\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleSystem_active_particle_target_index_get\", \"rna_ParticleSystem_active_particle_target_index_set\", \"rna_ParticleSystem_active_particle_target_index_range\")", "label(\"Active Particle Target Index\")"] },
            PropDef { identifier: "vertex_group_density", kind: "int", subtype: None, label: Some("Vertex Group Density"), description: Some("Vertex group to control density"), sdna: Some("vgroup[0]"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vgroup[0]\")", "label(\"Vertex Group Density\")", "description(\"Vertex group to control density\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "vertex_group_density", kind: "string", subtype: None, label: Some("Vertex Group Density"), description: Some("Vertex group to control density"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("\"rna_ParticleVGroup_name_get_0\", \"rna_ParticleVGroup_name_len_0\", \"rna_ParticleVGroup_name_set_0\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_0\", \"rna_ParticleVGroup_name_len_0\", \"rna_ParticleVGroup_name_set_0\")", "label(\"Vertex Group Density\")", "description(\"Vertex group to control density\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "invert_vertex_group_density", kind: "bool", subtype: None, label: Some("Vertex Group Density Negate"), description: Some("Negate the effect of the density vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_DENSITY)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_DENSITY))", "label(\"Vertex Group Density Negate\")", "description(\"Negate the effect of the density vertex group\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "vertex_group_velocity", kind: "string", subtype: None, label: Some("Vertex Group Velocity"), description: Some("Vertex group to control velocity"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("\"rna_ParticleVGroup_name_get_1\", \"rna_ParticleVGroup_name_len_1\", \"rna_ParticleVGroup_name_set_1\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_1\", \"rna_ParticleVGroup_name_len_1\", \"rna_ParticleVGroup_name_set_1\")", "label(\"Vertex Group Velocity\")", "description(\"Vertex group to control velocity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "invert_vertex_group_velocity", kind: "bool", subtype: None, label: Some("Vertex Group Velocity Negate"), description: Some("Negate the effect of the velocity vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_VEL)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_VEL))", "label(\"Vertex Group Velocity Negate\")", "description(\"Negate the effect of the velocity vertex group\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "vertex_group_length", kind: "string", subtype: None, label: Some("Vertex Group Length"), description: Some("Vertex group to control length"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: Some("\"rna_ParticleVGroup_name_get_2\", \"rna_ParticleVGroup_name_len_2\", \"rna_ParticleVGroup_name_set_2\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_2\", \"rna_ParticleVGroup_name_len_2\", \"rna_ParticleVGroup_name_set_2\")", "label(\"Vertex Group Length\")", "description(\"Vertex group to control length\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "invert_vertex_group_length", kind: "bool", subtype: None, label: Some("Vertex Group Length Negate"), description: Some("Negate the effect of the length vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_LENGTH)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_LENGTH))", "label(\"Vertex Group Length Negate\")", "description(\"Negate the effect of the length vertex group\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "vertex_group_clump", kind: "string", subtype: None, label: Some("Vertex Group Clump"), description: Some("Vertex group to control clump"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: Some("\"rna_ParticleVGroup_name_get_3\", \"rna_ParticleVGroup_name_len_3\", \"rna_ParticleVGroup_name_set_3\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_3\", \"rna_ParticleVGroup_name_len_3\", \"rna_ParticleVGroup_name_set_3\")", "label(\"Vertex Group Clump\")", "description(\"Vertex group to control clump\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "invert_vertex_group_clump", kind: "bool", subtype: None, label: Some("Vertex Group Clump Negate"), description: Some("Negate the effect of the clump vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_CLUMP)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_CLUMP))", "label(\"Vertex Group Clump Negate\")", "description(\"Negate the effect of the clump vertex group\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "vertex_group_kink", kind: "string", subtype: None, label: Some("Vertex Group Kink"), description: Some("Vertex group to control kink"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: Some("\"rna_ParticleVGroup_name_get_4\", \"rna_ParticleVGroup_name_len_4\", \"rna_ParticleVGroup_name_set_4\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_4\", \"rna_ParticleVGroup_name_len_4\", \"rna_ParticleVGroup_name_set_4\")", "label(\"Vertex Group Kink\")", "description(\"Vertex group to control kink\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "invert_vertex_group_kink", kind: "bool", subtype: None, label: Some("Vertex Group Kink Negate"), description: Some("Negate the effect of the kink vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_KINK)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_KINK))", "label(\"Vertex Group Kink Negate\")", "description(\"Negate the effect of the kink vertex group\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "vertex_group_roughness_1", kind: "string", subtype: None, label: Some("Vertex Group Roughness 1"), description: Some("Vertex group to control roughness 1"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: Some("\"rna_ParticleVGroup_name_get_5\", \"rna_ParticleVGroup_name_len_5\", \"rna_ParticleVGroup_name_set_5\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_5\", \"rna_ParticleVGroup_name_len_5\", \"rna_ParticleVGroup_name_set_5\")", "label(\"Vertex Group Roughness 1\")", "description(\"Vertex group to control roughness 1\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "invert_vertex_group_roughness_1", kind: "bool", subtype: None, label: Some("Vertex Group Roughness 1 Negate"), description: Some("Negate the effect of the roughness 1 vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_ROUGH1)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_ROUGH1))", "label(\"Vertex Group Roughness 1 Negate\")", "description(\"Negate the effect of the roughness 1 vertex group\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "vertex_group_roughness_2", kind: "string", subtype: None, label: Some("Vertex Group Roughness 2"), description: Some("Vertex group to control roughness 2"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: Some("\"rna_ParticleVGroup_name_get_6\", \"rna_ParticleVGroup_name_len_6\", \"rna_ParticleVGroup_name_set_6\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_6\", \"rna_ParticleVGroup_name_len_6\", \"rna_ParticleVGroup_name_set_6\")", "label(\"Vertex Group Roughness 2\")", "description(\"Vertex group to control roughness 2\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "invert_vertex_group_roughness_2", kind: "bool", subtype: None, label: Some("Vertex Group Roughness 2 Negate"), description: Some("Negate the effect of the roughness 2 vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_ROUGH2)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_ROUGH2))", "label(\"Vertex Group Roughness 2 Negate\")", "description(\"Negate the effect of the roughness 2 vertex group\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "vertex_group_roughness_end", kind: "string", subtype: None, label: Some("Vertex Group Roughness End"), description: Some("Vertex group to control roughness end"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: Some("\"rna_ParticleVGroup_name_get_7\", \"rna_ParticleVGroup_name_len_7\", \"rna_ParticleVGroup_name_set_7\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_7\", \"rna_ParticleVGroup_name_len_7\", \"rna_ParticleVGroup_name_set_7\")", "label(\"Vertex Group Roughness End\")", "description(\"Vertex group to control roughness end\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "invert_vertex_group_roughness_end", kind: "bool", subtype: None, label: Some("Vertex Group Roughness End Negate"), description: Some("Negate the effect of the roughness end vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_ROUGHE)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_ROUGHE))", "label(\"Vertex Group Roughness End Negate\")", "description(\"Negate the effect of the roughness end vertex group\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "vertex_group_size", kind: "string", subtype: None, label: Some("Vertex Group Size"), description: Some("Vertex group to control size"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("\"rna_ParticleVGroup_name_get_8\", \"rna_ParticleVGroup_name_len_8\", \"rna_ParticleVGroup_name_set_8\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_8\", \"rna_ParticleVGroup_name_len_8\", \"rna_ParticleVGroup_name_set_8\")", "label(\"Vertex Group Size\")", "description(\"Vertex group to control size\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "invert_vertex_group_size", kind: "bool", subtype: None, label: Some("Vertex Group Size Negate"), description: Some("Negate the effect of the size vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_SIZE)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_SIZE))", "label(\"Vertex Group Size Negate\")", "description(\"Negate the effect of the size vertex group\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "vertex_group_tangent", kind: "string", subtype: None, label: Some("Vertex Group Tangent"), description: Some("Vertex group to control tangent"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("\"rna_ParticleVGroup_name_get_9\", \"rna_ParticleVGroup_name_len_9\", \"rna_ParticleVGroup_name_set_9\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_9\", \"rna_ParticleVGroup_name_len_9\", \"rna_ParticleVGroup_name_set_9\")", "label(\"Vertex Group Tangent\")", "description(\"Vertex group to control tangent\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "invert_vertex_group_tangent", kind: "bool", subtype: None, label: Some("Vertex Group Tangent Negate"), description: Some("Negate the effect of the tangent vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_TAN)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_TAN))", "label(\"Vertex Group Tangent Negate\")", "description(\"Negate the effect of the tangent vertex group\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "vertex_group_rotation", kind: "string", subtype: None, label: Some("Vertex Group Rotation"), description: Some("Vertex group to control rotation"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("\"rna_ParticleVGroup_name_get_10\", \"rna_ParticleVGroup_name_len_10\", \"rna_ParticleVGroup_name_set_10\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_10\", \"rna_ParticleVGroup_name_len_10\", \"rna_ParticleVGroup_name_set_10\")", "label(\"Vertex Group Rotation\")", "description(\"Vertex group to control rotation\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "invert_vertex_group_rotation", kind: "bool", subtype: None, label: Some("Vertex Group Rotation Negate"), description: Some("Negate the effect of the rotation vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_ROT)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_ROT))", "label(\"Vertex Group Rotation Negate\")", "description(\"Negate the effect of the rotation vertex group\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "vertex_group_field", kind: "string", subtype: None, label: Some("Vertex Group Field"), description: Some("Vertex group to control field"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("\"rna_ParticleVGroup_name_get_11\", \"rna_ParticleVGroup_name_len_11\", \"rna_ParticleVGroup_name_set_11\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_11\", \"rna_ParticleVGroup_name_len_11\", \"rna_ParticleVGroup_name_set_11\")", "label(\"Vertex Group Field\")", "description(\"Vertex group to control field\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "invert_vertex_group_field", kind: "bool", subtype: None, label: Some("Vertex Group Field Negate"), description: Some("Negate the effect of the field vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_EFFECTOR)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_EFFECTOR))", "label(\"Vertex Group Field Negate\")", "description(\"Negate the effect of the field vertex group\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "vertex_group_twist", kind: "string", subtype: None, label: Some("Vertex Group Twist"), description: Some("Vertex group to control twist"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: Some("\"rna_ParticleVGroup_name_get_12\", \"rna_ParticleVGroup_name_len_12\", \"rna_ParticleVGroup_name_set_12\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleVGroup_name_get_12\", \"rna_ParticleVGroup_name_len_12\", \"rna_ParticleVGroup_name_set_12\")", "label(\"Vertex Group Twist\")", "description(\"Vertex group to control twist\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "invert_vertex_group_twist", kind: "bool", subtype: None, label: Some("Vertex Group Twist Negate"), description: Some("Negate the effect of the twist vertex group"), sdna: Some("vg_neg"), sdna_flag: Some("(1 << PSYS_VG_TWIST)"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"vg_neg\", (1 << PSYS_VG_TWIST))", "label(\"Vertex Group Twist Negate\")", "description(\"Negate the effect of the twist vertex group\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "point_cache", kind: "pointer", subtype: None, label: Some("Point Cache"), description: None, sdna: Some("pointcache"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("PointCache"), lib_overridable: Some(true), extra: &["never_null()", "sdna(\"pointcache\")", "struct_type(\"PointCache\")", "label(\"Point Cache\")"] },
            PropDef { identifier: "has_multiple_caches", kind: "bool", subtype: None, label: Some("Multiple Caches"), description: Some("Particle system has multiple point caches"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_ParticleSystem_multiple_caches_get\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleSystem_multiple_caches_get\")", "editable(false)", "label(\"Multiple Caches\")", "description(\"Particle system has multiple point caches\")"] },
            PropDef { identifier: "parent", kind: "pointer", subtype: None, label: Some("Parent"), description: Some("Use this object's coordinate system instead of global coordinate system"), sdna: Some("parent"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["sdna(\"parent\")", "editable()", "overridable_library()", "label(\"Parent\")", "description(\"Use this object's coordinate system instead of global coordinate system\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "is_editable", kind: "bool", subtype: None, label: Some("Editable"), description: Some("Particle system can be edited in particle mode"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_ParticleSystem_editable_get\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleSystem_editable_get\")", "editable(false)", "label(\"Editable\")", "description(\"Particle system can be edited in particle mode\")"] },
            PropDef { identifier: "is_edited", kind: "bool", subtype: None, label: Some("Edited"), description: Some("Particle system has been edited in particle mode"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_ParticleSystem_edited_get\""), items: None, struct_type: None, lib_overridable: Some(true), extra: &["funcs(\"rna_ParticleSystem_edited_get\")", "editable(false)", "label(\"Edited\")", "description(\"Particle system has been edited in particle mode\")"] },
            PropDef { identifier: "dt_frac", kind: "float", subtype: None, label: Some("Timestep"), description: Some("The current simulation time step size, as a fraction of a frame"), sdna: None, sdna_flag: None, range: Some((0.009900990099009901, 1.0)), range_raw: Some("1.0f / 101.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(true), extra: &["range(1.0f / 101.0f, 1.0f)", "label(\"Timestep\")", "description(\"The current simulation time step size, as a fraction of a frame\")", "editable(false)"] },
        ],
        functions: &[
            FuncDef { identifier: "co_hair", callback: "BKE_particle_co_hair", description: Some("Obtain cache hair data"),
                extra: &["description(\"Obtain cache hair data\")"],
                params: &[
                    PropDef { identifier: "object", kind: "pointer", subtype: None, label: Some(""), description: Some("Object"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Object"), lib_overridable: None, extra: &["struct_type(\"Object\")", "label(\"\")", "description(\"Object\")", "never_null()", "required()"] },
                    PropDef { identifier: "particle_no", kind: "int", subtype: None, label: Some("Particle no"), description: None, sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Particle no\")", "range(INT_MIN, INT_MAX)"] },
                    PropDef { identifier: "step", kind: "int", subtype: None, label: Some("step no"), description: None, sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"step no\")", "range(INT_MIN, INT_MAX)"] },
                    PropDef { identifier: "co", kind: "float_array", subtype: Some("3"), label: Some("Co"), description: Some("Exported hairkey location"), sdna: None, sdna_flag: None, range: Some((-3.4028235e+38, 3.4028235e+38)), range_raw: Some("-FLT_MAX, FLT_MAX"), soft_range: Some((-10000.0, 10000.0)), step: Some(1.0), precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_XYZ)", "label(\"Co\")", "description(\"Exported hairkey location\")", "range(-FLT_MAX, FLT_MAX)", "soft_range(-1e4, 1e4)", "step(1)", "function_output()"] },
                ] },
            FuncDef { identifier: "uv_on_emitter", callback: "BKE_particle_uv_on_emitter", description: Some("Obtain uv for all particles"),
                extra: &["description(\"Obtain uv for all particles\")", "use_reports()"],
                params: &[
                    PropDef { identifier: "modifier", kind: "pointer", subtype: None, label: Some(""), description: Some("Particle modifier"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ParticleSystemModifier"), lib_overridable: None, extra: &["struct_type(\"ParticleSystemModifier\")", "label(\"\")", "description(\"Particle modifier\")", "never_null()", "required()"] },
                    PropDef { identifier: "particle", kind: "pointer", subtype: None, label: Some(""), description: Some("Particle"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Particle"), lib_overridable: None, extra: &["struct_type(\"Particle\")", "label(\"\")", "description(\"Particle\")", "never_null()", "required()"] },
                    PropDef { identifier: "particle_no", kind: "int", subtype: None, label: Some("Particle no"), description: None, sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Particle no\")", "range(INT_MIN, INT_MAX)"] },
                    PropDef { identifier: "uv_no", kind: "int", subtype: None, label: Some("UV no"), description: None, sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"UV no\")", "range(INT_MIN, INT_MAX)"] },
                    PropDef { identifier: "uv", kind: "float_array", subtype: Some("2"), label: None, description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_COORDS)", "function_output()"] },
                ] },
            FuncDef { identifier: "mcol_on_emitter", callback: "BKE_particle_mcol_on_emitter", description: Some("Obtain mcol for all particles"),
                extra: &["use_reports()", "description(\"Obtain mcol for all particles\")"],
                params: &[
                    PropDef { identifier: "modifier", kind: "pointer", subtype: None, label: Some(""), description: Some("Particle modifier"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ParticleSystemModifier"), lib_overridable: None, extra: &["struct_type(\"ParticleSystemModifier\")", "label(\"\")", "description(\"Particle modifier\")", "never_null()", "required()"] },
                    PropDef { identifier: "particle", kind: "pointer", subtype: None, label: Some(""), description: Some("Particle"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("Particle"), lib_overridable: None, extra: &["struct_type(\"Particle\")", "label(\"\")", "description(\"Particle\")", "never_null()", "required()"] },
                    PropDef { identifier: "particle_no", kind: "int", subtype: None, label: Some("Particle no"), description: None, sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"Particle no\")", "range(INT_MIN, INT_MAX)"] },
                    PropDef { identifier: "vcol_no", kind: "int", subtype: None, label: Some("vcol no"), description: None, sdna: None, sdna_flag: None, range: Some((-2147483648.0, 2147483647.0)), range_raw: Some("INT_MIN, INT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["label(\"vcol no\")", "range(INT_MIN, INT_MAX)"] },
                    PropDef { identifier: "mcol", kind: "float_array", subtype: Some("3"), label: None, description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: None, extra: &["add_args(PROP_COLOR)", "function_output()"] },
                ] },
        ],
    },
    StructDef {
        name: "ParticleSettingsTextureSlot", parent: Some("TextureSlot"), sdna: Some("MTex"), label: Some("Particle Settings Texture Slot"), description: Some("Texture slot for textures in a Particle Settings data-block"), icon: None,
        extra: &["sdna(\"MTex\")", "label(\"Particle Settings Texture Slot\")", "description(\"Texture slot for textures in a Particle Settings data-block\")"],
        properties: &[
            PropDef { identifier: "texture_coords", kind: "enum", subtype: None, label: Some("Texture Coordinates"), description: Some("Texture coordinates used to map the texture onto the background"), sdna: Some("texco"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset_dependency\""), funcs: None, items: Some("texco_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"texco\")", "items(texco_items)", "translation_context(BLT_I18NCONTEXT_ID_TEXTURE)", "label(\"Texture Coordinates\")", "description(\"Texture coordinates used to map the texture onto the background\")", "update(\"rna_Particle_reset_dependency\")"] },
            PropDef { identifier: "object", kind: "pointer", subtype: None, label: Some("Object"), description: Some("Object to use for mapping with Object texture coordinates"), sdna: Some("object"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset_dependency\""), funcs: None, items: None, struct_type: Some("Object"), lib_overridable: Some(true), extra: &["sdna(\"object\")", "struct_type(\"Object\")", "editable()", "overridable_library()", "label(\"Object\")", "description(\"Object to use for mapping with Object texture coordinates\")", "update(\"rna_Particle_reset_dependency\")"] },
            PropDef { identifier: "uv_layer", kind: "string", subtype: None, label: Some("UV Map"), description: Some("UV map to use for mapping with UV texture coordinates"), sdna: Some("uvname"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"uvname\")", "label(\"UV Map\")", "description(\"UV map to use for mapping with UV texture coordinates\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "mapping_x", kind: "enum", subtype: None, label: Some("X Mapping"), description: None, sdna: Some("projx"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: Some("prop_x_mapping_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"projx\")", "items(prop_x_mapping_items)", "label(\"X Mapping\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "mapping_y", kind: "enum", subtype: None, label: Some("Y Mapping"), description: None, sdna: Some("projy"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: Some("prop_y_mapping_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"projy\")", "items(prop_y_mapping_items)", "label(\"Y Mapping\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "mapping_z", kind: "enum", subtype: None, label: Some("Z Mapping"), description: None, sdna: Some("projz"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: Some("prop_z_mapping_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"projz\")", "items(prop_z_mapping_items)", "label(\"Z Mapping\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "mapping", kind: "enum", subtype: None, label: Some("Mapping"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: Some("prop_mapping_items"), struct_type: None, lib_overridable: Some(false), extra: &["items(prop_mapping_items)", "label(\"Mapping\")", "translation_context(BLT_I18NCONTEXT_ID_IMAGE)", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_map_time", kind: "bool", subtype: None, label: Some("Emission Time"), description: Some("Affect the emission time of the particles"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_TIME"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_TIME)", "label(\"Emission Time\")", "description(\"Affect the emission time of the particles\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_map_life", kind: "bool", subtype: None, label: Some("Life Time"), description: Some("Affect the life time of the particles"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_LIFE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_LIFE)", "label(\"Life Time\")", "description(\"Affect the life time of the particles\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_map_density", kind: "bool", subtype: None, label: Some("Density"), description: Some("Affect the density of the particles"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_DENS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_DENS)", "label(\"Density\")", "description(\"Affect the density of the particles\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_map_size", kind: "bool", subtype: None, label: Some("Size"), description: Some("Affect the particle size"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_SIZE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_SIZE)", "label(\"Size\")", "description(\"Affect the particle size\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_map_velocity", kind: "bool", subtype: None, label: Some("Initial Velocity"), description: Some("Affect the particle initial velocity"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_IVEL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_IVEL)", "label(\"Initial Velocity\")", "description(\"Affect the particle initial velocity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_map_field", kind: "bool", subtype: None, label: Some("Force Field"), description: Some("Affect the particle force fields"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_FIELD"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_FIELD)", "label(\"Force Field\")", "description(\"Affect the particle force fields\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_map_gravity", kind: "bool", subtype: None, label: Some("Gravity"), description: Some("Affect the particle gravity"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_GRAVITY"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_GRAVITY)", "label(\"Gravity\")", "description(\"Affect the particle gravity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_map_damp", kind: "bool", subtype: None, label: Some("Damp"), description: Some("Affect the particle velocity damping"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_DAMP"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_DAMP)", "label(\"Damp\")", "description(\"Affect the particle velocity damping\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "use_map_clump", kind: "bool", subtype: None, label: Some("Clump"), description: Some("Affect the child clumping"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_CLUMP"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_CLUMP)", "label(\"Clump\")", "description(\"Affect the child clumping\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_map_kink_amp", kind: "bool", subtype: None, label: Some("Kink Amplitude"), description: Some("Affect the child kink amplitude"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_KINK_AMP"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_KINK_AMP)", "label(\"Kink Amplitude\")", "description(\"Affect the child kink amplitude\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "use_map_kink_freq", kind: "bool", subtype: None, label: Some("Kink Frequency"), description: Some("Affect the child kink frequency"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_KINK_FREQ"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_KINK_FREQ)", "label(\"Kink Frequency\")", "description(\"Affect the child kink frequency\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "use_map_rough", kind: "bool", subtype: None, label: Some("Rough"), description: Some("Affect the child rough"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_ROUGH"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_ROUGH)", "label(\"Rough\")", "description(\"Affect the child rough\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "use_map_length", kind: "bool", subtype: None, label: Some("Length"), description: Some("Affect the child hair length"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_LENGTH"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_LENGTH)", "label(\"Length\")", "description(\"Affect the child hair length\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "use_map_twist", kind: "bool", subtype: None, label: Some("Twist"), description: Some("Affect the child twist"), sdna: Some("mapto"), sdna_flag: Some("PAMAP_TWIST"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"mapto\", PAMAP_TWIST)", "label(\"Twist\")", "description(\"Affect the child twist\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "time_factor", kind: "float", subtype: None, label: Some("Emission Time Factor"), description: Some("Amount texture affects particle emission time"), sdna: Some("timefac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"timefac\")", "soft_range(0, 1)", "label(\"Emission Time Factor\")", "description(\"Amount texture affects particle emission time\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "life_factor", kind: "float", subtype: None, label: Some("Life Time Factor"), description: Some("Amount texture affects particle life time"), sdna: Some("lifefac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"lifefac\")", "soft_range(0, 1)", "label(\"Life Time Factor\")", "description(\"Amount texture affects particle life time\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "density_factor", kind: "float", subtype: None, label: Some("Density Factor"), description: Some("Amount texture affects particle density"), sdna: Some("padensfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"padensfac\")", "soft_range(0, 1)", "label(\"Density Factor\")", "description(\"Amount texture affects particle density\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "size_factor", kind: "float", subtype: None, label: Some("Size Factor"), description: Some("Amount texture affects physical particle size"), sdna: Some("sizefac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"sizefac\")", "soft_range(0, 1)", "label(\"Size Factor\")", "description(\"Amount texture affects physical particle size\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "velocity_factor", kind: "float", subtype: None, label: Some("Velocity Factor"), description: Some("Amount texture affects particle initial velocity"), sdna: Some("ivelfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"ivelfac\")", "soft_range(0, 1)", "label(\"Velocity Factor\")", "description(\"Amount texture affects particle initial velocity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "field_factor", kind: "float", subtype: None, label: Some("Field Factor"), description: Some("Amount texture affects particle force fields"), sdna: Some("fieldfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"fieldfac\")", "soft_range(0, 1)", "label(\"Field Factor\")", "description(\"Amount texture affects particle force fields\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "gravity_factor", kind: "float", subtype: None, label: Some("Gravity Factor"), description: Some("Amount texture affects particle gravity"), sdna: Some("gravityfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"gravityfac\")", "soft_range(0, 1)", "label(\"Gravity Factor\")", "description(\"Amount texture affects particle gravity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "damp_factor", kind: "float", subtype: None, label: Some("Damp Factor"), description: Some("Amount texture affects particle damping"), sdna: Some("dampfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"dampfac\")", "soft_range(0, 1)", "label(\"Damp Factor\")", "description(\"Amount texture affects particle damping\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "length_factor", kind: "float", subtype: None, label: Some("Length Factor"), description: Some("Amount texture affects child hair length"), sdna: Some("lengthfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"lengthfac\")", "soft_range(0, 1)", "label(\"Length Factor\")", "description(\"Amount texture affects child hair length\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "clump_factor", kind: "float", subtype: None, label: Some("Clump Factor"), description: Some("Amount texture affects child clump"), sdna: Some("clumpfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"clumpfac\")", "soft_range(0, 1)", "label(\"Clump Factor\")", "description(\"Amount texture affects child clump\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_amp_factor", kind: "float", subtype: None, label: Some("Kink Amplitude Factor"), description: Some("Amount texture affects child kink amplitude"), sdna: Some("kinkampfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"kinkampfac\")", "soft_range(0, 1)", "label(\"Kink Amplitude Factor\")", "description(\"Amount texture affects child kink amplitude\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_freq_factor", kind: "float", subtype: None, label: Some("Kink Frequency Factor"), description: Some("Amount texture affects child kink frequency"), sdna: Some("kinkfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"kinkfac\")", "soft_range(0, 1)", "label(\"Kink Frequency Factor\")", "description(\"Amount texture affects child kink frequency\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "rough_factor", kind: "float", subtype: None, label: Some("Rough Factor"), description: Some("Amount texture affects child roughness"), sdna: Some("roughfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"roughfac\")", "soft_range(0, 1)", "label(\"Rough Factor\")", "description(\"Amount texture affects child roughness\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "twist_factor", kind: "float", subtype: None, label: Some("Twist Factor"), description: Some("Amount texture affects child twist"), sdna: Some("twistfac"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"twistfac\")", "soft_range(0, 1)", "label(\"Twist Factor\")", "description(\"Amount texture affects child twist\")", "update(\"rna_Particle_redo_child\")"] },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "ParticleSettings", parent: Some("ID"), sdna: None, label: Some("Particle Settings"), description: Some("Particle settings, reusable by multiple particle systems"), icon: Some("ICON_PARTICLE_DATA"),
        extra: &["label(\"Particle Settings\")", "description(\"Particle settings, reusable by multiple particle systems\")", "icon(ICON_PARTICLE_DATA)", "external_common(rna_def_mtex_common(brna, srna, \"rna_ParticleSettings_mtex_begin\", \"rna_ParticleSettings_active_texture_get\", \"rna_ParticleSettings_active_texture_set\", nullptr, \"ParticleSettingsTextureSlot\", \"ParticleSettingsTextureSlots\", \"rna_Particle_reset_dependency\", nullptr))", "external_common(rna_def_animdata_common(srna))"],
        properties: &[
            PropDef { identifier: "is_fluid", kind: "bool", subtype: None, label: Some("Fluid"), description: Some("Particles were created by a fluid simulation"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_PartSettings_is_fluid_get\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["editable(false)", "funcs(\"rna_PartSettings_is_fluid_get\")", "label(\"Fluid\")", "description(\"Particles were created by a fluid simulation\")"] },
            PropDef { identifier: "use_react_start_end", kind: "bool", subtype: None, label: Some("Start/End"), description: Some("Give birth to unreacted particles eventually"), sdna: Some("flag"), sdna_flag: Some("PART_REACT_STA_END"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_REACT_STA_END)", "animatable(false)", "label(\"Start/End\")", "description(\"Give birth to unreacted particles eventually\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_react_multiple", kind: "bool", subtype: None, label: Some("Multi React"), description: Some("React multiple times"), sdna: Some("flag"), sdna_flag: Some("PART_REACT_MULTIPLE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_REACT_MULTIPLE)", "animatable(false)", "label(\"Multi React\")", "description(\"React multiple times\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_regrow_hair", kind: "bool", subtype: None, label: Some("Regrow"), description: Some("Regrow hair for each frame"), sdna: Some("flag"), sdna_flag: Some("PART_HAIR_REGROW"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_HAIR_REGROW)", "label(\"Regrow\")", "description(\"Regrow hair for each frame\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "show_unborn", kind: "bool", subtype: None, label: Some("Unborn"), description: Some("Show particles before they are emitted"), sdna: Some("flag"), sdna_flag: Some("PART_UNBORN"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_UNBORN)", "label(\"Unborn\")", "description(\"Show particles before they are emitted\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_dead", kind: "bool", subtype: None, label: Some("Died"), description: Some("Show particles after they have died"), sdna: Some("flag"), sdna_flag: Some("PART_DIED"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_DIED)", "label(\"Died\")", "description(\"Show particles after they have died\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_emit_random", kind: "bool", subtype: None, label: Some("Random"), description: Some("Emit in random order of elements"), sdna: Some("flag"), sdna_flag: Some("PART_TRAND"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_TRAND)", "animatable(false)", "label(\"Random\")", "description(\"Emit in random order of elements\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_even_distribution", kind: "bool", subtype: None, label: Some("Even Distribution"), description: Some("Use even distribution from faces based on face areas or edge lengths"), sdna: Some("flag"), sdna_flag: Some("PART_EDISTR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_EDISTR)", "animatable(false)", "label(\"Even Distribution\")", "description(\"Use even distribution from faces based on face areas or edge lengths\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_die_on_collision", kind: "bool", subtype: None, label: Some("Die on Hit"), description: Some("Particles die when they collide with a deflector object"), sdna: Some("flag"), sdna_flag: Some("PART_DIE_ON_COL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_DIE_ON_COL)", "animatable(false)", "label(\"Die on Hit\")", "description(\"Particles die when they collide with a deflector object\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_size_deflect", kind: "bool", subtype: None, label: Some("Size Deflect"), description: Some("Use particle's size in deflection"), sdna: Some("flag"), sdna_flag: Some("PART_SIZE_DEFL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_SIZE_DEFL)", "animatable(false)", "label(\"Size Deflect\")", "description(\"Use particle's size in deflection\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_rotations", kind: "bool", subtype: None, label: Some("Rotations"), description: Some("Calculate particle rotations"), sdna: Some("flag"), sdna_flag: Some("PART_ROTATIONS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_ROTATIONS)", "animatable(false)", "label(\"Rotations\")", "description(\"Calculate particle rotations\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_dynamic_rotation", kind: "bool", subtype: None, label: Some("Dynamic"), description: Some("Particle rotations are affected by collisions and effectors"), sdna: Some("flag"), sdna_flag: Some("PART_ROT_DYN"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_ROT_DYN)", "animatable(false)", "label(\"Dynamic\")", "description(\"Particle rotations are affected by collisions and effectors\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_multiply_size_mass", kind: "bool", subtype: None, label: Some("Mass from Size"), description: Some("Multiply mass by particle size"), sdna: Some("flag"), sdna_flag: Some("PART_SIZEMASS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_SIZEMASS)", "animatable(false)", "label(\"Mass from Size\")", "description(\"Multiply mass by particle size\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_advanced_hair", kind: "bool", subtype: None, label: Some("Advanced"), description: Some("Use full physics calculations for growing hair"), sdna: Some("flag"), sdna_flag: Some("PART_HIDE_ADVANCED_HAIR [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna_negative(\"flag\", PART_HIDE_ADVANCED_HAIR)", "animatable(false)", "label(\"Advanced\")", "description(\"Use full physics calculations for growing hair\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "lock_boids_to_surface", kind: "bool", subtype: None, label: Some("Boids 2D"), description: Some("Constrain boids to a surface"), sdna: Some("flag"), sdna_flag: Some("PART_BOIDS_2D"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_BOIDS_2D)", "label(\"Boids 2D\")", "description(\"Constrain boids to a surface\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_hair_bspline", kind: "bool", subtype: None, label: Some("B-Spline"), description: Some("Interpolate hair using B-Splines"), sdna: Some("flag"), sdna_flag: Some("PART_HAIR_BSPLINE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_HAIR_BSPLINE)", "label(\"B-Spline\")", "description(\"Interpolate hair using B-Splines\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "invert_grid", kind: "bool", subtype: None, label: Some("Invert Grid"), description: Some("Invert what is considered object and what is not"), sdna: Some("flag"), sdna_flag: Some("PART_GRID_INVERT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_GRID_INVERT)", "label(\"Invert Grid\")", "description(\"Invert what is considered object and what is not\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "hexagonal_grid", kind: "bool", subtype: None, label: Some("Hexagonal Grid"), description: Some("Create the grid in a hexagonal pattern"), sdna: Some("flag"), sdna_flag: Some("PART_GRID_HEXAGONAL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_GRID_HEXAGONAL)", "label(\"Hexagonal Grid\")", "description(\"Create the grid in a hexagonal pattern\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "apply_effector_to_children", kind: "bool", subtype: None, label: Some("Affect Children"), description: Some("Apply effectors to children"), sdna: Some("flag"), sdna_flag: Some("PART_CHILD_EFFECT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_CHILD_EFFECT)", "label(\"Affect Children\")", "description(\"Apply effectors to children\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "create_long_hair_children", kind: "bool", subtype: None, label: Some("Long Hair"), description: Some("Calculate children that suit long hair well"), sdna: Some("flag"), sdna_flag: Some("PART_CHILD_LONG_HAIR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_CHILD_LONG_HAIR)", "label(\"Long Hair\")", "description(\"Calculate children that suit long hair well\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "apply_guide_to_children", kind: "bool", subtype: None, label: Some("apply_guide_to_children"), description: None, sdna: Some("flag"), sdna_flag: Some("PART_CHILD_GUIDE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_CHILD_GUIDE)", "label(\"apply_guide_to_children\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_self_effect", kind: "bool", subtype: None, label: Some("Self Effect"), description: Some("Particle effectors affect themselves"), sdna: Some("flag"), sdna_flag: Some("PART_SELF_EFFECT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"flag\", PART_SELF_EFFECT)", "label(\"Self Effect\")", "description(\"Particle effectors affect themselves\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "type", kind: "enum", subtype: None, label: Some("Type"), description: Some("Particle type"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_change_type\""), funcs: Some("nullptr, nullptr, \"rna_Particle_type_itemf\""), items: Some("part_type_items"), struct_type: None, lib_overridable: Some(false), extra: &["items(part_type_items)", "animatable(false)", "funcs(nullptr, nullptr, \"rna_Particle_type_itemf\")", "label(\"Type\")", "description(\"Particle type\")", "update(\"rna_Particle_change_type\")"] },
            PropDef { identifier: "emit_from", kind: "enum", subtype: None, label: Some("Emit From"), description: Some("Where to emit particles from"), sdna: Some("from"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("nullptr, nullptr, \"rna_Particle_from_itemf\""), items: Some("part_reactor_from_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"from\")", "items(part_reactor_from_items)", "animatable(false)", "funcs(nullptr, nullptr, \"rna_Particle_from_itemf\")", "label(\"Emit From\")", "description(\"Where to emit particles from\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "distribution", kind: "enum", subtype: None, label: Some("Distribution"), description: Some("How to distribute particles on selected element"), sdna: Some("distr"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("nullptr, nullptr, \"rna_Particle_dist_itemf\""), items: Some("part_dist_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"distr\")", "animatable(false)", "items(part_dist_items)", "funcs(nullptr, nullptr, \"rna_Particle_dist_itemf\")", "label(\"Distribution\")", "description(\"How to distribute particles on selected element\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "physics_type", kind: "enum", subtype: None, label: Some("Physics Type"), description: Some("Particle physics type"), sdna: Some("phystype"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_change_physics_type\""), funcs: None, items: Some("phys_type_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"phystype\")", "animatable(false)", "items(phys_type_items)", "label(\"Physics Type\")", "description(\"Particle physics type\")", "update(\"rna_Particle_change_physics_type\")"] },
            PropDef { identifier: "rotation_mode", kind: "enum", subtype: None, label: Some("Orientation Axis"), description: Some("Particle orientation axis (does not affect Explode modifier's results)"), sdna: Some("rotmode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: Some("rot_mode_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rotmode\")", "animatable(false)", "items(rot_mode_items)", "label(\"Orientation Axis\")", "description(\"Particle orientation axis (does not affect Explode modifier's results)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "angular_velocity_mode", kind: "enum", subtype: None, label: Some("Angular Velocity Axis"), description: Some("What axis is used to change particle rotation with time"), sdna: Some("avemode"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: Some("ave_mode_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"avemode\")", "animatable(false)", "items(ave_mode_items)", "label(\"Angular Velocity Axis\")", "description(\"What axis is used to change particle rotation with time\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "react_event", kind: "enum", subtype: None, label: Some("React On"), description: Some("The event of target particles to react on"), sdna: Some("reactevent"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: Some("react_event_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"reactevent\")", "animatable(false)", "items(react_event_items)", "label(\"React On\")", "description(\"The event of target particles to react on\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "show_guide_hairs", kind: "bool", subtype: None, label: Some("Guide Hairs"), description: Some("Show guide hairs"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_GUIDE_HAIRS"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_GUIDE_HAIRS)", "label(\"Guide Hairs\")", "description(\"Show guide hairs\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "show_hair_grid", kind: "bool", subtype: None, label: Some("Guide Hairs"), description: Some("Show hair simulation grid"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_HAIR_GRID"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_HAIR_GRID)", "label(\"Guide Hairs\")", "description(\"Show hair simulation grid\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "show_velocity", kind: "bool", subtype: None, label: Some("Velocity"), description: Some("Show particle velocity"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_VEL"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_VEL)", "label(\"Velocity\")", "description(\"Show particle velocity\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "show_size", kind: "bool", subtype: None, label: Some("Size"), description: Some("Show particle size"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_SIZE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_SIZE)", "label(\"Size\")", "description(\"Show particle size\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "show_health", kind: "bool", subtype: None, label: Some("Health"), description: Some("Display boid health"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_HEALTH"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_HEALTH)", "label(\"Health\")", "description(\"Display boid health\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_absolute_path_time", kind: "bool", subtype: None, label: Some("Absolute Path Time"), description: Some("Path timing is in absolute frames"), sdna: Some("draw"), sdna_flag: Some("PART_ABS_PATH_TIME"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_abspathtime_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_ABS_PATH_TIME)", "label(\"Absolute Path Time\")", "description(\"Path timing is in absolute frames\")", "update(\"rna_Particle_abspathtime_update\")"] },
            PropDef { identifier: "use_parent_particles", kind: "bool", subtype: None, label: Some("Parents"), description: Some("Render parent particles"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_PARENT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_PARENT)", "label(\"Parents\")", "description(\"Render parent particles\")", "translation_context(BLT_I18NCONTEXT_ID_PARTICLESETTINGS)", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "show_number", kind: "bool", subtype: None, label: Some("Number"), description: Some("Show particle number"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_NUM"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_NUM)", "label(\"Number\")", "description(\"Show particle number\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_collection_pick_random", kind: "bool", subtype: None, label: Some("Pick Random"), description: Some("Pick objects from collection randomly"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_RAND_GR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_RAND_GR)", "label(\"Pick Random\")", "description(\"Pick objects from collection randomly\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_collection_count", kind: "bool", subtype: None, label: Some("Use Count"), description: Some("Use object multiple times in the same collection"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_COUNT_GR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_count\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_COUNT_GR)", "label(\"Use Count\")", "description(\"Use object multiple times in the same collection\")", "update(\"rna_Particle_redo_count\")"] },
            PropDef { identifier: "use_global_instance", kind: "bool", subtype: None, label: Some("Global"), description: Some("Use object's global coordinates for duplication"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_GLOBAL_OB"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_GLOBAL_OB)", "label(\"Global\")", "description(\"Use object's global coordinates for duplication\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_rotation_instance", kind: "bool", subtype: None, label: Some("Rotation"), description: Some("Use object's rotation for duplication (global x-axis is aligned particle rotation axis)"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_ROTATE_OB"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_ROTATE_OB)", "label(\"Rotation\")", "description(\"Use object's rotation for duplication (global x-axis is aligned \" \"particle rotation axis)\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_scale_instance", kind: "bool", subtype: None, label: Some("Scale"), description: Some("Use object's scale for duplication"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_NO_SCALE_OB [sdna_negative]"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna_negative(\"draw\", PART_DRAW_NO_SCALE_OB)", "label(\"Scale\")", "description(\"Use object's scale for duplication\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_render_adaptive", kind: "bool", subtype: None, label: Some("Adaptive Render"), description: Some("Display steps of the particle path"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_REN_ADAPT"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_REN_ADAPT)", "label(\"Adaptive Render\")", "description(\"Display steps of the particle path\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_velocity_length", kind: "bool", subtype: None, label: Some("Speed"), description: Some("Multiply line length by particle speed"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_VEL_LENGTH"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_VEL_LENGTH)", "label(\"Speed\")", "description(\"Multiply line length by particle speed\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_whole_collection", kind: "bool", subtype: None, label: Some("Whole Collection"), description: Some("Use whole collection at once"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_WHOLE_GR"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_WHOLE_GR)", "label(\"Whole Collection\")", "description(\"Use whole collection at once\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_strand_primitive", kind: "bool", subtype: None, label: Some("Strand Render"), description: Some("Use the strand primitive for rendering"), sdna: Some("draw"), sdna_flag: Some("PART_DRAW_REN_STRAND"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw\", PART_DRAW_REN_STRAND)", "label(\"Strand Render\")", "description(\"Use the strand primitive for rendering\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "display_method", kind: "enum", subtype: None, label: Some("Particle Display"), description: Some("How particles are displayed in viewport"), sdna: Some("draw_as"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: Some("nullptr, nullptr, \"rna_Particle_draw_as_itemf\""), items: Some("part_draw_as_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw_as\")", "items(part_draw_as_items)", "funcs(nullptr, nullptr, \"rna_Particle_draw_as_itemf\")", "label(\"Particle Display\")", "description(\"How particles are displayed in viewport\")", "translation_context(BLT_I18NCONTEXT_ID_PARTICLESETTINGS)", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "render_type", kind: "enum", subtype: None, label: Some("Particle Rendering"), description: Some("How particles are rendered"), sdna: Some("ren_as"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: Some("nullptr, nullptr, \"rna_Particle_ren_as_itemf\""), items: Some("part_ren_as_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"ren_as\")", "items(part_ren_as_items)", "funcs(nullptr, nullptr, \"rna_Particle_ren_as_itemf\")", "label(\"Particle Rendering\")", "description(\"How particles are rendered\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "display_color", kind: "enum", subtype: None, label: Some("Display Color"), description: Some("Display additional particle data as a color"), sdna: Some("draw_col"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: Some("draw_col_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw_col\")", "items(draw_col_items)", "label(\"Display Color\")", "description(\"Display additional particle data as a color\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "display_size", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Display Size"), description: Some("Size of particles on viewport"), sdna: Some("draw_size"), sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0, 1000"), soft_range: Some((0.0, 100.0)), step: Some(1.0), precision: Some(-1), default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw_size\")", "range(0, 1000)", "soft_range(0, 100)", "step(1)", "precision(-1)", "label(\"Display Size\")", "description(\"Size of particles on viewport\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "child_type", kind: "enum", subtype: None, label: Some("Children From"), description: Some("Create child particles"), sdna: Some("childtype"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: Some("child_type_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"childtype\")", "items(child_type_items)", "label(\"Children From\")", "description(\"Create child particles\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "display_step", kind: "int", subtype: None, label: Some("Steps"), description: Some("How many steps paths are displayed with (power of 2)"), sdna: Some("draw_step"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0, 10"), soft_range: Some((0.0, 7.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"draw_step\")", "range(0, 10)", "soft_range(0, 7)", "label(\"Steps\")", "description(\"How many steps paths are displayed with (power of 2)\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "render_step", kind: "int", subtype: None, label: Some("Render"), description: Some("How many steps paths are rendered with (power of 2)"), sdna: Some("ren_step"), sdna_flag: None, range: Some((0.0, 20.0)), range_raw: Some("0, 20"), soft_range: Some((0.0, 9.0)), step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"ren_step\")", "range(0, 20)", "soft_range(0, 9)", "label(\"Render\")", "description(\"How many steps paths are rendered with (power of 2)\")"] },
            PropDef { identifier: "hair_step", kind: "int", subtype: None, label: Some("Segments"), description: Some("Number of hair segments"), sdna: None, sdna_flag: None, range: Some((2.0, 32767.0)), range_raw: Some("2, SHRT_MAX"), soft_range: Some((2.0, 50.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(2, SHRT_MAX)", "soft_range(2, 50)", "animatable(false)", "label(\"Segments\")", "description(\"Number of hair segments\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "bending_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Random Bending Stiffness"), description: Some("Random stiffness of hairs"), sdna: Some("bending_random"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_cloth_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"bending_random\")", "range(0.0f, 1.0f)", "label(\"Random Bending Stiffness\")", "description(\"Random stiffness of hairs\")", "update(\"rna_Particle_cloth_update\")"] },
            PropDef { identifier: "keys_step", kind: "int", subtype: None, label: Some("Keys Step"), description: None, sdna: None, sdna_flag: None, range: Some((0.0, 32767.0)), range_raw: Some("0, SHRT_MAX"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(0, SHRT_MAX)", "label(\"Keys Step\")"] },
            PropDef { identifier: "adaptive_angle", kind: "int", subtype: None, label: Some("Degrees"), description: Some("How many degrees path has to curve to make another render segment"), sdna: Some("adapt_angle"), sdna_flag: None, range: Some((0.0, 45.0)), range_raw: Some("0, 45"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"adapt_angle\")", "range(0, 45)", "label(\"Degrees\")", "description(\"How many degrees path has to curve to make another render segment\")"] },
            PropDef { identifier: "adaptive_pixel", kind: "int", subtype: None, label: Some("Pixel"), description: Some("How many pixels path has to cover to make another render segment"), sdna: Some("adapt_pix"), sdna_flag: None, range: Some((0.0, 50.0)), range_raw: Some("0, 50"), soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"adapt_pix\")", "range(0, 50)", "label(\"Pixel\")", "description(\"How many pixels path has to cover to make another render segment\")"] },
            PropDef { identifier: "display_percentage", kind: "int", subtype: Some("PROP_PERCENTAGE"), label: Some("Display"), description: Some("Percentage of particles to display in 3D view"), sdna: Some("disp"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0, 100"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"disp\")", "range(0, 100)", "label(\"Display\")", "description(\"Percentage of particles to display in 3D view\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "material", kind: "int", subtype: None, label: Some("Material Index"), description: Some("Index of material slot used for rendering particles"), sdna: Some("omat"), sdna_flag: None, range: Some((1.0, 32767.0)), range_raw: Some("1, 32767"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"omat\")", "range(1, 32767)", "label(\"Material Index\")", "description(\"Index of material slot used for rendering particles\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "material_slot", kind: "enum", subtype: None, label: Some("Material Slot"), description: Some("Material slot used for rendering particles"), sdna: Some("omat"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: Some("nullptr, nullptr, \"rna_Particle_Material_itemf\""), items: Some("rna_enum_dummy_DEFAULT_items"), struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"omat\")", "items(rna_enum_dummy_DEFAULT_items)", "funcs(nullptr, nullptr, \"rna_Particle_Material_itemf\")", "label(\"Material Slot\")", "description(\"Material slot used for rendering particles\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "integrator", kind: "enum", subtype: None, label: Some("Integration"), description: Some("Algorithm used to calculate physics, from the fastest to the most stable and accurate: Midpoint, Euler, Verlet, RK4"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: Some("integrator_type_items"), struct_type: None, lib_overridable: Some(false), extra: &["items(integrator_type_items)", "label(\"Integration\")", "description(\"Algorithm used to calculate physics, from the fastest to the \" \"most stable and accurate: Midpoint, Euler, Verlet, RK4\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "kink", kind: "enum", subtype: None, label: Some("Kink"), description: Some("Type of periodic offset on the path"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: Some("kink_type_items"), struct_type: None, lib_overridable: Some(false), extra: &["items(kink_type_items)", "label(\"Kink\")", "description(\"Type of periodic offset on the path\")", "translation_context(BLT_I18NCONTEXT_ID_PARTICLESETTINGS)", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_axis", kind: "enum", subtype: None, label: Some("Axis"), description: Some("Which axis to use for offset"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: Some("rna_enum_axis_xyz_items"), struct_type: None, lib_overridable: Some(false), extra: &["items(rna_enum_axis_xyz_items)", "label(\"Axis\")", "description(\"Which axis to use for offset\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "color_maximum", kind: "float", subtype: None, label: Some("Color Maximum"), description: Some("Maximum length of the particle color vector"), sdna: Some("color_vec_max"), sdna_flag: None, range: Some((0.01, 100.0)), range_raw: Some("0.01f, 100.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"color_vec_max\")", "range(0.01f, 100.0f)", "label(\"Color Maximum\")", "description(\"Maximum length of the particle color vector\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "frame_start", kind: "float", subtype: Some("PROP_TIME"), label: Some("Start"), description: Some("Frame number to start emitting particles"), sdna: Some("sta"), sdna_flag: None, range: Some((-1048574.0, 1048574.0)), range_raw: Some("MINAFRAMEF, MAXFRAMEF"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("nullptr, \"rna_PartSettings_start_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"sta\")", "range(MINAFRAMEF, MAXFRAMEF)", "animatable(false)", "funcs(nullptr, \"rna_PartSettings_start_set\")", "label(\"Start\")", "description(\"Frame number to start emitting particles\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "frame_end", kind: "float", subtype: Some("PROP_TIME"), label: Some("End"), description: Some("Frame number to stop emitting particles"), sdna: Some("end"), sdna_flag: None, range: Some((-1048574.0, 1048574.0)), range_raw: Some("MINAFRAMEF, MAXFRAMEF"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("nullptr, \"rna_PartSettings_end_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"end\")", "range(MINAFRAMEF, MAXFRAMEF)", "animatable(false)", "funcs(nullptr, \"rna_PartSettings_end_set\")", "label(\"End\")", "description(\"Frame number to stop emitting particles\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "lifetime", kind: "float", subtype: Some("PROP_TIME"), label: Some("Lifetime"), description: Some("Life span of the particles"), sdna: None, sdna_flag: None, range: Some((1.0, 1048574.0)), range_raw: Some("1.0f, MAXFRAMEF"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(1.0f, MAXFRAMEF)", "label(\"Lifetime\")", "description(\"Life span of the particles\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "lifetime_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Random"), description: Some("Give the particle life a random variation"), sdna: Some("randlife"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"randlife\")", "range(0.0f, 1.0f)", "label(\"Random\")", "description(\"Give the particle life a random variation\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "time_tweak", kind: "float", subtype: None, label: Some("Tweak"), description: Some("A multiplier for physics timestep (1.0 means one frame = 1/25 seconds)"), sdna: Some("timetweak"), sdna_flag: None, range: Some((0.0, 100.0)), range_raw: Some("0.0f, 100.0f"), soft_range: Some((0.0, 10.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"timetweak\")", "range(0.0f, 100.0f)", "soft_range(0, 10)", "step(1)", "label(\"Tweak\")", "description(\"A multiplier for physics timestep (1.0 means one frame = 1/25 seconds)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "timestep", kind: "float", subtype: None, label: Some("Timestep"), description: Some("The simulation timestep per frame (seconds per frame)"), sdna: None, sdna_flag: None, range: Some((0.0001, 100.0)), range_raw: Some("0.0001, 100.0"), soft_range: Some((0.01, 10.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("\"rna_PartSettings_timestep_get\", \"rna_PartSettings_timestep_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_PartSettings_timestep_get\", \"rna_PartSettings_timestep_set\")", "range(0.0001, 100.0)", "soft_range(0.01, 10)", "step(1)", "label(\"Timestep\")", "description(\"The simulation timestep per frame (seconds per frame)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "use_adaptive_subframes", kind: "bool", subtype: None, label: Some("Automatic Subframes"), description: Some("Automatically set the number of subframes"), sdna: Some("time_flag"), sdna_flag: Some("PART_TIME_AUTOSF"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"time_flag\", PART_TIME_AUTOSF)", "label(\"Automatic Subframes\")", "description(\"Automatically set the number of subframes\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "subframes", kind: "int", subtype: None, label: Some("Subframes"), description: Some("Subframes to simulate for improved stability and finer granularity simulations (dt = timestep / (subframes + 1))"), sdna: None, sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0, 1000"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(0, 1000)", "label(\"Subframes\")", "description(\"Subframes to simulate for improved stability and finer granularity simulations \" \"(dt = timestep / (subframes + 1))\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "courant_target", kind: "float", subtype: None, label: Some("Adaptive Subframe Threshold"), description: Some("The relative distance a particle can move before requiring more subframes (target Courant number); 0.01 to 0.3 is the recommended range"), sdna: None, sdna_flag: None, range: Some((0.0001, 10.0)), range_raw: Some("0.0001, 10"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(0.0001, 10)", "label(\"Adaptive Subframe Threshold\")", "description(\"The relative distance a particle can move before requiring more subframes \" \"(target Courant number); 0.01 to 0.3 is the recommended range\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "jitter_factor", kind: "float", subtype: None, label: Some("Amount"), description: Some("Amount of jitter applied to the sampling"), sdna: Some("jitfac"), sdna_flag: None, range: Some((0.0, 2.0)), range_raw: Some("0.0f, 2.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["animatable(false)", "sdna(\"jitfac\")", "range(0.0f, 2.0f)", "label(\"Amount\")", "description(\"Amount of jitter applied to the sampling\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "effect_hair", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Stiffness"), description: Some("Hair stiffness for effectors"), sdna: Some("eff_hair"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"eff_hair\")", "range(0.0f, 1.0f)", "label(\"Stiffness\")", "description(\"Hair stiffness for effectors\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "count", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Number"), description: Some("Total number of particles"), sdna: Some("totpart"), sdna_flag: None, range: None, range_raw: None, soft_range: Some((0.0, 1000000.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"totpart\")", "animatable(false)", "soft_range(0, 1000000)", "label(\"Number\")", "description(\"Total number of particles\")", "translation_context(BLT_I18NCONTEXT_AMOUNT)", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "userjit", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Particles/Face"), description: Some("Emission locations per face (0 = automatic)"), sdna: Some("userjit"), sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0, 1000"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"userjit\")", "animatable(false)", "range(0, 1000)", "label(\"Particles/Face\")", "description(\"Emission locations per face (0 = automatic)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "grid_resolution", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Resolution"), description: Some("The resolution of the particle grid"), sdna: Some("grid_res"), sdna_flag: None, range: Some((1.0, 250.0)), range_raw: Some("1, 250"), soft_range: Some((1.0, 50.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"grid_res\")", "animatable(false)", "range(1, 250)", "soft_range(1, 50)", "label(\"Resolution\")", "description(\"The resolution of the particle grid\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "grid_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Grid Randomness"), description: Some("Add random offset to the grid locations"), sdna: Some("grid_rand"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"grid_rand\")", "range(0.0f, 1.0f)", "label(\"Grid Randomness\")", "description(\"Add random offset to the grid locations\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "effector_amount", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Effector Number"), description: Some("How many particles are effectors (0 is all particles)"), sdna: None, sdna_flag: None, range: Some((0.0, 10000.0)), range_raw: Some("0, 10000"), soft_range: Some((0.0, 100.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(0, 10000)", "soft_range(0, 100)", "label(\"Effector Number\")", "description(\"How many particles are effectors (0 is all particles)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "normal_factor", kind: "float", subtype: Some("PROP_VELOCITY"), label: Some("Normal"), description: Some("Let the surface normal give the particle a starting velocity"), sdna: Some("normfac"), sdna_flag: None, range: Some((-1000.0, 1000.0)), range_raw: Some("-1000.0f, 1000.0f"), soft_range: Some((0.0, 100.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"normfac\")", "range(-1000.0f, 1000.0f)", "soft_range(0, 100)", "step(1)", "label(\"Normal\")", "description(\"Let the surface normal give the particle a starting velocity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "object_factor", kind: "float", subtype: None, label: Some("Object Velocity"), description: Some("Let the object give the particle a starting velocity"), sdna: Some("obfac"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((-1.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"obfac\")", "range(-200.0f, 200.0f)", "soft_range(-1.0f, 1.0f)", "step(0.1)", "label(\"Object Velocity\")", "description(\"Let the object give the particle a starting velocity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "factor_random", kind: "float", subtype: None, label: Some("Random"), description: Some("Give the starting velocity a random variation"), sdna: Some("randfac"), sdna_flag: None, range: Some((0.0, 200.0)), range_raw: Some("0.0f, 200.0f"), soft_range: Some((0.0, 100.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"randfac\")", "range(0.0f, 200.0f)", "soft_range(0, 100)", "step(1)", "label(\"Random\")", "description(\"Give the starting velocity a random variation\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "particle_factor", kind: "float", subtype: None, label: Some("Particle"), description: Some("Let the target particle give the particle a starting velocity"), sdna: Some("partfac"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((-1.0, 1.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"partfac\")", "range(-200.0f, 200.0f)", "soft_range(-1.0f, 1.0f)", "step(0.1)", "label(\"Particle\")", "description(\"Let the target particle give the particle a starting velocity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "tangent_factor", kind: "float", subtype: Some("PROP_VELOCITY"), label: Some("Tangent"), description: Some("Let the surface tangent give the particle a starting velocity"), sdna: Some("tanfac"), sdna_flag: None, range: Some((-1000.0, 1000.0)), range_raw: Some("-1000.0f, 1000.0f"), soft_range: Some((-100.0, 100.0)), step: Some(1.0), precision: Some(2), default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"tanfac\")", "range(-1000.0f, 1000.0f)", "soft_range(-100, 100)", "step(1)", "precision(2)", "label(\"Tangent\")", "description(\"Let the surface tangent give the particle a starting velocity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "tangent_phase", kind: "float", subtype: None, label: Some("Rotation"), description: Some("Rotate the surface tangent"), sdna: Some("tanphase"), sdna_flag: None, range: Some((-1.0, 1.0)), range_raw: Some("-1.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"tanphase\")", "range(-1.0f, 1.0f)", "label(\"Rotation\")", "description(\"Rotate the surface tangent\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "reactor_factor", kind: "float", subtype: None, label: Some("Reactor"), description: Some("Let the vector away from the target particle's location give the particle a starting velocity"), sdna: Some("reactfac"), sdna_flag: None, range: Some((-10.0, 10.0)), range_raw: Some("-10.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"reactfac\")", "range(-10.0f, 10.0f)", "label(\"Reactor\")", "description(\"Let the vector away from the target particle's location give the particle \" \"a starting velocity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "object_align_factor", kind: "float_array", subtype: Some("3"), label: Some("Object Aligned"), description: Some("Let the emitter object orientation give the particle a starting velocity"), sdna: Some("ob_vel"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((-100.0, 100.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["add_args(PROP_VELOCITY)", "sdna(\"ob_vel\")", "range(-200.0f, 200.0f)", "soft_range(-100, 100)", "step(1)", "label(\"Object Aligned\")", "description(\"Let the emitter object orientation give the particle a starting velocity\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "angular_velocity_factor", kind: "float", subtype: None, label: Some("Angular Velocity"), description: Some("Angular velocity amount (in radians per second)"), sdna: Some("avefac"), sdna_flag: None, range: Some((-200.0, 200.0)), range_raw: Some("-200.0f, 200.0f"), soft_range: Some((-100.0, 100.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"avefac\")", "range(-200.0f, 200.0f)", "soft_range(-100, 100)", "label(\"Angular Velocity\")", "description(\"Angular velocity amount (in radians per second)\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "phase_factor", kind: "float", subtype: None, label: Some("Phase"), description: Some("Rotation around the chosen orientation axis"), sdna: Some("phasefac"), sdna_flag: None, range: Some((-1.0, 1.0)), range_raw: Some("-1.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"phasefac\")", "range(-1.0f, 1.0f)", "label(\"Phase\")", "description(\"Rotation around the chosen orientation axis\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "rotation_factor_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Random Orientation"), description: Some("Randomize particle orientation"), sdna: Some("randrotfac"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"randrotfac\")", "range(0.0f, 1.0f)", "label(\"Random Orientation\")", "description(\"Randomize particle orientation\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "phase_factor_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Random Phase"), description: Some("Randomize rotation around the chosen orientation axis"), sdna: Some("randphasefac"), sdna_flag: None, range: Some((0.0, 2.0)), range_raw: Some("0.0f, 2.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"randphasefac\")", "range(0.0f, 2.0f)", "label(\"Random Phase\")", "description(\"Randomize rotation around the chosen orientation axis\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "hair_length", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Hair Length"), description: Some("Length of the hair"), sdna: None, sdna_flag: None, range: Some((0.0, 1000.0)), range_raw: Some("0.0f, 1000.0f"), soft_range: Some((0.0, 10.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: Some("\"rna_PartSetting_hairlength_get\", \"rna_PartSetting_hairlength_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_PartSetting_hairlength_get\", \"rna_PartSetting_hairlength_set\")", "range(0.0f, 1000.0f)", "soft_range(0.0f, 10.0f)", "step(1)", "label(\"Hair Length\")", "description(\"Length of the hair\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "mass", kind: "float", subtype: Some("PROP_MASS"), label: Some("Mass"), description: Some("Mass of the particles"), sdna: None, sdna_flag: None, range: Some((1e-08, 100000.0)), range_raw: Some("0.00000001f, 100000.0f"), soft_range: Some((0.01, 100.0)), step: Some(1.0), precision: Some(4), default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(0.00000001f, 100000.0f)", "soft_range(0.01, 100)", "step(1)", "precision(4)", "label(\"Mass\")", "description(\"Mass of the particles\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "particle_size", kind: "float", subtype: None, label: Some("Size"), description: Some("The size of the particles"), sdna: Some("size"), sdna_flag: None, range: Some((0.001, 100000.0)), range_raw: Some("0.001f, 100000.0f"), soft_range: Some((0.01, 100.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"size\")", "range(0.001f, 100000.0f)", "soft_range(0.01, 100)", "step(1)", "label(\"Size\")", "description(\"The size of the particles\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "size_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Random Size"), description: Some("Give the particle size a random variation"), sdna: Some("randsize"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"randsize\")", "range(0.0f, 1.0f)", "label(\"Random Size\")", "description(\"Give the particle size a random variation\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "collision_collection", kind: "pointer", subtype: None, label: Some("Collision Collection"), description: Some("Limit colliders to this collection"), sdna: Some("collision_group"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset_dependency\""), funcs: None, items: None, struct_type: Some("Collection"), lib_overridable: Some(true), extra: &["struct_type(\"Collection\")", "sdna(\"collision_group\")", "editable()", "overridable_library()", "label(\"Collision Collection\")", "description(\"Limit colliders to this collection\")", "update(\"rna_Particle_reset_dependency\")"] },
            PropDef { identifier: "drag_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Drag"), description: Some("Amount of air drag"), sdna: Some("dragfac"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"dragfac\")", "range(0.0f, 1.0f)", "label(\"Drag\")", "description(\"Amount of air drag\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "brownian_factor", kind: "float", subtype: None, label: Some("Brownian"), description: Some("Amount of random, erratic particle movement"), sdna: Some("brownfac"), sdna_flag: None, range: Some((0.0, 200.0)), range_raw: Some("0.0f, 200.0f"), soft_range: Some((0.0, 20.0)), step: Some(1.0), precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"brownfac\")", "range(0.0f, 200.0f)", "soft_range(0, 20)", "step(1)", "label(\"Brownian\")", "description(\"Amount of random, erratic particle movement\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "damping", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Damp"), description: Some("Amount of damping"), sdna: Some("dampfac"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_reset\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"dampfac\")", "range(0.0f, 1.0f)", "label(\"Damp\")", "description(\"Amount of damping\")", "update(\"rna_Particle_reset\")"] },
            PropDef { identifier: "length_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Random Length"), description: Some("Give path length a random variation"), sdna: Some("randlength"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"randlength\")", "range(0.0f, 1.0f)", "label(\"Random Length\")", "description(\"Give path length a random variation\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "child_percent", kind: "int", subtype: None, label: Some("Children Per Parent"), description: Some("Number of children per parent"), sdna: Some("child_percent"), sdna_flag: None, range: Some((0.0, 100000.0)), range_raw: Some("0, 100000"), soft_range: Some((0.0, 1000.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"child_percent\")", "range(0, 100000)", "soft_range(0, 1000)", "label(\"Children Per Parent\")", "description(\"Number of children per parent\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "rendered_child_count", kind: "int", subtype: None, label: Some("Rendered Children"), description: Some("Number of children per parent for rendering"), sdna: Some("child_render_percent"), sdna_flag: None, range: Some((0.0, 100000.0)), range_raw: Some("0, 100000"), soft_range: Some((0.0, 10000.0)), step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"child_render_percent\")", "range(0, 100000)", "soft_range(0, 10000)", "label(\"Rendered Children\")", "description(\"Number of children per parent for rendering\")"] },
            PropDef { identifier: "virtual_parents", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Virtual Parents"), description: Some("Relative amount of virtual parents"), sdna: Some("parents"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"parents\")", "range(0.0f, 1.0f)", "label(\"Virtual Parents\")", "description(\"Relative amount of virtual parents\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "child_size", kind: "float", subtype: None, label: Some("Child Size"), description: Some("A multiplier for the child particle size"), sdna: Some("childsize"), sdna_flag: None, range: Some((0.001, 100000.0)), range_raw: Some("0.001f, 100000.0f"), soft_range: Some((0.01, 100.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"childsize\")", "range(0.001f, 100000.0f)", "soft_range(0.01f, 100.0f)", "step(0.1)", "label(\"Child Size\")", "description(\"A multiplier for the child particle size\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "child_size_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Random Child Size"), description: Some("Random variation to the size of the child particles"), sdna: Some("childrandsize"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"childrandsize\")", "range(0.0f, 1.0f)", "label(\"Random Child Size\")", "description(\"Random variation to the size of the child particles\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "child_radius", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Child Radius"), description: Some("Radius of children around parent"), sdna: Some("childrad"), sdna_flag: None, range: Some((0.0, 100000.0)), range_raw: Some("0.0f, 100000.0f"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"childrad\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 10.0f)", "step(0.1)", "label(\"Child Radius\")", "description(\"Radius of children around parent\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "child_roundness", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Child Roundness"), description: Some("Roundness of children around parent"), sdna: Some("childflat"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"childflat\")", "range(0.0f, 1.0f)", "label(\"Child Roundness\")", "description(\"Roundness of children around parent\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "clump_factor", kind: "float", subtype: None, label: Some("Clump"), description: Some("Amount of clumping"), sdna: Some("clumpfac"), sdna_flag: None, range: Some((-1.0, 1.0)), range_raw: Some("-1.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"clumpfac\")", "range(-1.0f, 1.0f)", "label(\"Clump\")", "description(\"Amount of clumping\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "clump_shape", kind: "float", subtype: None, label: Some("Shape"), description: Some("Shape of clumping"), sdna: Some("clumppow"), sdna_flag: None, range: Some((-0.999, 0.999)), range_raw: Some("-0.999f, 0.999f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"clumppow\")", "range(-0.999f, 0.999f)", "label(\"Shape\")", "description(\"Shape of clumping\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "use_clump_curve", kind: "bool", subtype: None, label: Some("Use Clump Curve"), description: Some("Use a curve to define clump tapering"), sdna: Some("child_flag"), sdna_flag: Some("PART_CHILD_USE_CLUMP_CURVE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_ParticleSettings_use_clump_curve_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"child_flag\", PART_CHILD_USE_CLUMP_CURVE)", "label(\"Use Clump Curve\")", "description(\"Use a curve to define clump tapering\")", "update(\"rna_ParticleSettings_use_clump_curve_update\")"] },
            PropDef { identifier: "clump_curve", kind: "pointer", subtype: None, label: Some("Clump Curve"), description: Some("Curve defining clump tapering"), sdna: Some("clumpcurve"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: Some(false), extra: &["sdna(\"clumpcurve\")", "struct_type(\"CurveMapping\")", "editable(false)", "label(\"Clump Curve\")", "description(\"Curve defining clump tapering\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "use_clump_noise", kind: "bool", subtype: None, label: Some("Use Clump Noise"), description: Some("Create random clumps around the parent"), sdna: Some("child_flag"), sdna_flag: Some("PART_CHILD_USE_CLUMP_NOISE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"child_flag\", PART_CHILD_USE_CLUMP_NOISE)", "label(\"Use Clump Noise\")", "description(\"Create random clumps around the parent\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "clump_noise_size", kind: "float", subtype: None, label: Some("Clump Noise Size"), description: Some("Size of clump noise"), sdna: Some("clump_noise_size"), sdna_flag: None, range: Some((1e-05, 100000.0)), range_raw: Some("0.00001f, 100000.0f"), soft_range: Some((0.01, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"clump_noise_size\")", "range(0.00001f, 100000.0f)", "soft_range(0.01f, 10.0f)", "step(0.1f)", "label(\"Clump Noise Size\")", "description(\"Size of clump noise\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_amplitude", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Amplitude"), description: Some("The amplitude of the offset"), sdna: Some("kink_amp"), sdna_flag: None, range: Some((-100000.0, 100000.0)), range_raw: Some("-100000.0f, 100000.0f"), soft_range: Some((-10.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"kink_amp\")", "range(-100000.0f, 100000.0f)", "soft_range(-10.0f, 10.0f)", "step(0.1)", "label(\"Amplitude\")", "description(\"The amplitude of the offset\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_amplitude_clump", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Amplitude Clump"), description: Some("How much clump affects kink amplitude"), sdna: Some("kink_amp_clump"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"kink_amp_clump\")", "range(0.0f, 1.0f)", "label(\"Amplitude Clump\")", "description(\"How much clump affects kink amplitude\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_amplitude_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Amplitude Random"), description: Some("Random variation of the amplitude"), sdna: Some("kink_amp_random"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"kink_amp_random\")", "range(0.0f, 1.0f)", "label(\"Amplitude Random\")", "description(\"Random variation of the amplitude\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_frequency", kind: "float", subtype: None, label: Some("Frequency"), description: Some("The frequency of the offset (1/total length)"), sdna: Some("kink_freq"), sdna_flag: None, range: Some((-100000.0, 100000.0)), range_raw: Some("-100000.0f, 100000.0f"), soft_range: Some((-10.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"kink_freq\")", "range(-100000.0f, 100000.0f)", "soft_range(-10.0f, 10.0f)", "step(0.1)", "label(\"Frequency\")", "description(\"The frequency of the offset (1/total length)\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_shape", kind: "float", subtype: None, label: Some("Shape"), description: Some("Adjust the offset to the beginning/end"), sdna: None, sdna_flag: None, range: Some((-0.999, 0.999)), range_raw: Some("-0.999f, 0.999f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(-0.999f, 0.999f)", "label(\"Shape\")", "description(\"Adjust the offset to the beginning/end\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_flat", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Flatness"), description: Some("How flat the hairs are"), sdna: None, sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(0.0f, 1.0f)", "label(\"Flatness\")", "description(\"How flat the hairs are\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_extra_steps", kind: "int", subtype: None, label: Some("Extra Steps"), description: Some("Extra steps for resolution of special kink features"), sdna: None, sdna_flag: None, range: Some((1.0, 2147483647.0)), range_raw: Some("1, INT_MAX"), soft_range: Some((1.0, 100.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(1, INT_MAX)", "soft_range(1, 100)", "label(\"Extra Steps\")", "description(\"Extra steps for resolution of special kink features\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "kink_axis_random", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Axis Random"), description: Some("Random variation of the orientation"), sdna: None, sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(0.0f, 1.0f)", "label(\"Axis Random\")", "description(\"Random variation of the orientation\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "roughness_1", kind: "float", subtype: None, label: Some("Roughness 1"), description: Some("Amount of location dependent roughness"), sdna: Some("rough1"), sdna_flag: None, range: Some((0.0, 100000.0)), range_raw: Some("0.0f, 100000.0f"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rough1\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 10.0f)", "step(0.1)", "label(\"Roughness 1\")", "description(\"Amount of location dependent roughness\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "roughness_1_size", kind: "float", subtype: None, label: Some("Size 1"), description: Some("Size of location dependent roughness"), sdna: Some("rough1_size"), sdna_flag: None, range: Some((0.01, 100000.0)), range_raw: Some("0.01f, 100000.0f"), soft_range: Some((0.01, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rough1_size\")", "range(0.01f, 100000.0f)", "soft_range(0.01f, 10.0f)", "step(0.1)", "label(\"Size 1\")", "description(\"Size of location dependent roughness\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "roughness_2", kind: "float", subtype: None, label: Some("Roughness 2"), description: Some("Amount of random roughness"), sdna: Some("rough2"), sdna_flag: None, range: Some((0.0, 100000.0)), range_raw: Some("0.0f, 100000.0f"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rough2\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 10.0f)", "step(0.1)", "label(\"Roughness 2\")", "description(\"Amount of random roughness\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "roughness_2_size", kind: "float", subtype: None, label: Some("Size 2"), description: Some("Size of random roughness"), sdna: Some("rough2_size"), sdna_flag: None, range: Some((0.01, 100000.0)), range_raw: Some("0.01f, 100000.0f"), soft_range: Some((0.01, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rough2_size\")", "range(0.01f, 100000.0f)", "soft_range(0.01f, 10.0f)", "step(0.1)", "label(\"Size 2\")", "description(\"Size of random roughness\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "roughness_2_threshold", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Threshold"), description: Some("Amount of particles left untouched by random roughness"), sdna: Some("rough2_thres"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rough2_thres\")", "range(0.0f, 1.0f)", "label(\"Threshold\")", "description(\"Amount of particles left untouched by random roughness\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "roughness_endpoint", kind: "float", subtype: None, label: Some("Roughness Endpoint"), description: Some("Amount of endpoint roughness"), sdna: Some("rough_end"), sdna_flag: None, range: Some((0.0, 100000.0)), range_raw: Some("0.0f, 100000.0f"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rough_end\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 10.0f)", "step(0.1)", "label(\"Roughness Endpoint\")", "description(\"Amount of endpoint roughness\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "roughness_end_shape", kind: "float", subtype: None, label: Some("Shape"), description: Some("Shape of endpoint roughness"), sdna: Some("rough_end_shape"), sdna_flag: None, range: Some((0.0, 10.0)), range_raw: Some("0.0f, 10.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rough_end_shape\")", "range(0.0f, 10.0f)", "label(\"Shape\")", "description(\"Shape of endpoint roughness\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "use_roughness_curve", kind: "bool", subtype: None, label: Some("Use Roughness Curve"), description: Some("Use a curve to define roughness"), sdna: Some("child_flag"), sdna_flag: Some("PART_CHILD_USE_ROUGH_CURVE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_ParticleSettings_use_roughness_curve_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"child_flag\", PART_CHILD_USE_ROUGH_CURVE)", "label(\"Use Roughness Curve\")", "description(\"Use a curve to define roughness\")", "update(\"rna_ParticleSettings_use_roughness_curve_update\")"] },
            PropDef { identifier: "roughness_curve", kind: "pointer", subtype: None, label: Some("Roughness Curve"), description: Some("Curve defining roughness"), sdna: Some("roughcurve"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: Some(false), extra: &["sdna(\"roughcurve\")", "struct_type(\"CurveMapping\")", "editable(false)", "label(\"Roughness Curve\")", "description(\"Curve defining roughness\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "child_length", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Length"), description: Some("Length of child paths"), sdna: Some("clength"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"clength\")", "range(0.0f, 1.0f)", "label(\"Length\")", "description(\"Length of child paths\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "child_length_threshold", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Threshold"), description: Some("Amount of particles left untouched by child path length"), sdna: Some("clength_thres"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"clength_thres\")", "range(0.0f, 1.0f)", "label(\"Threshold\")", "description(\"Amount of particles left untouched by child path length\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "child_parting_factor", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Parting Factor"), description: Some("Create parting in the children based on parent strands"), sdna: Some("parting_fac"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"parting_fac\")", "range(0.0f, 1.0f)", "label(\"Parting Factor\")", "description(\"Create parting in the children based on parent strands\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "child_parting_min", kind: "float", subtype: None, label: Some("Parting Minimum"), description: Some("Minimum root to tip angle (tip distance/root distance for long hair)"), sdna: Some("parting_min"), sdna_flag: None, range: Some((0.0, 180.0)), range_raw: Some("0.0f, 180.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"parting_min\")", "range(0.0f, 180.0f)", "label(\"Parting Minimum\")", "description(\"Minimum root to tip angle (tip distance/root distance for long hair)\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "child_parting_max", kind: "float", subtype: None, label: Some("Parting Maximum"), description: Some("Maximum root to tip angle (tip distance/root distance for long hair)"), sdna: Some("parting_max"), sdna_flag: None, range: Some((0.0, 180.0)), range_raw: Some("0.0f, 180.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"parting_max\")", "range(0.0f, 180.0f)", "label(\"Parting Maximum\")", "description(\"Maximum root to tip angle (tip distance/root distance for long hair)\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "branch_threshold", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Threshold"), description: Some("Threshold of branching"), sdna: Some("branch_thres"), sdna_flag: None, range: Some((0.0, 1.0)), range_raw: Some("0.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"branch_thres\")", "range(0.0f, 1.0f)", "label(\"Threshold\")", "description(\"Threshold of branching\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "line_length_tail", kind: "float", subtype: None, label: Some("Tail"), description: Some("Length of the line's tail"), sdna: None, sdna_flag: None, range: Some((0.0, 100000.0)), range_raw: Some("0.0f, 100000.0f"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: Some("\"rna_PartSetting_linelentail_get\", \"rna_PartSetting_linelentail_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_PartSetting_linelentail_get\", \"rna_PartSetting_linelentail_set\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 10.0f)", "step(0.1)", "label(\"Tail\")", "description(\"Length of the line's tail\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "line_length_head", kind: "float", subtype: None, label: Some("Head"), description: Some("Length of the line's head"), sdna: None, sdna_flag: None, range: Some((0.0, 100000.0)), range_raw: Some("0.0f, 100000.0f"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: Some("\"rna_PartSetting_linelenhead_get\", \"rna_PartSetting_linelenhead_set\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_PartSetting_linelenhead_get\", \"rna_PartSetting_linelenhead_set\")", "range(0.0f, 100000.0f)", "soft_range(0.0f, 10.0f)", "step(0.1)", "label(\"Head\")", "description(\"Length of the line's head\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "path_start", kind: "float", subtype: None, label: Some("Path Start"), description: Some("Starting time of path"), sdna: Some("path_start"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: Some("nullptr, nullptr, \"rna_PartSetting_pathstartend_range\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"path_start\")", "funcs(nullptr, nullptr, \"rna_PartSetting_pathstartend_range\")", "label(\"Path Start\")", "description(\"Starting time of path\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "path_end", kind: "float", subtype: None, label: Some("Path End"), description: Some("End time of path"), sdna: Some("path_end"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: Some("nullptr, nullptr, \"rna_PartSetting_pathstartend_range\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"path_end\")", "funcs(nullptr, nullptr, \"rna_PartSetting_pathstartend_range\")", "label(\"Path End\")", "description(\"End time of path\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "trail_count", kind: "int", subtype: None, label: Some("Trail Count"), description: Some("Number of trail particles"), sdna: Some("trail_count"), sdna_flag: None, range: Some((1.0, 100000.0)), range_raw: Some("1, 100000"), soft_range: Some((1.0, 100.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"trail_count\")", "range(1, 100000)", "soft_range(1, 100)", "label(\"Trail Count\")", "description(\"Number of trail particles\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "keyed_loops", kind: "int", subtype: None, label: Some("Loop Count"), description: Some("Number of times the keys are looped"), sdna: Some("keyed_loops"), sdna_flag: None, range: Some((1.0, 10000.0)), range_raw: Some("1.0f, 10000.0f"), soft_range: Some((1.0, 100.0)), step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"keyed_loops\")", "range(1.0f, 10000.0f)", "soft_range(1.0f, 100.0f)", "label(\"Loop Count\")", "description(\"Number of times the keys are looped\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "use_modifier_stack", kind: "bool", subtype: None, label: Some("Use Modifier Stack"), description: Some("Emit particles from mesh with modifiers applied (must use same subdivision surface level for viewport and render for correct results)"), sdna: Some("use_modifier_stack"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_change_type\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"use_modifier_stack\")", "label(\"Use Modifier Stack\")", "description(\"Emit particles from mesh with modifiers applied \" \"(must use same subdivision surface level for viewport and render for correct results)\")", "update(\"rna_Particle_change_type\")"] },
            PropDef { identifier: "instance_collection", kind: "pointer", subtype: None, label: Some("Instance Collection"), description: Some("Show objects in this collection in place of particles"), sdna: Some("instance_collection"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_count\""), funcs: None, items: None, struct_type: Some("Collection"), lib_overridable: Some(true), extra: &["sdna(\"instance_collection\")", "struct_type(\"Collection\")", "editable()", "id_refcount()", "overridable_library()", "label(\"Instance Collection\")", "description(\"Show objects in this collection in place of particles\")", "update(\"rna_Particle_redo_count\")"] },
            PropDef { identifier: "instance_weights", kind: "collection", subtype: None, label: Some("Instance Collection Weights"), description: Some("Weights for all of the objects in the instance collection"), sdna: Some("instance_weights"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("ParticleDupliWeight"), lib_overridable: Some(false), extra: &["sdna(\"instance_weights\")", "struct_type(\"ParticleDupliWeight\")", "label(\"Instance Collection Weights\")", "description(\"Weights for all of the objects in the instance collection\")"] },
            PropDef { identifier: "active_instanceweight", kind: "pointer", subtype: None, label: Some("Active Instance Object"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_ParticleDupliWeight_active_get\""), items: None, struct_type: Some("ParticleDupliWeight"), lib_overridable: Some(false), extra: &["struct_type(\"ParticleDupliWeight\")", "funcs(\"rna_ParticleDupliWeight_active_get\")", "label(\"Active Instance Object\")"] },
            PropDef { identifier: "active_instanceweight_index", kind: "int", subtype: Some("PROP_UNSIGNED"), label: Some("Active Instance Object Index"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_ParticleDupliWeight_active_index_get\", \"rna_ParticleDupliWeight_active_index_set\", \"rna_ParticleDupliWeight_active_index_range\""), items: None, struct_type: None, lib_overridable: Some(false), extra: &["funcs(\"rna_ParticleDupliWeight_active_index_get\", \"rna_ParticleDupliWeight_active_index_set\", \"rna_ParticleDupliWeight_active_index_range\")", "label(\"Active Instance Object Index\")"] },
            PropDef { identifier: "instance_object", kind: "pointer", subtype: None, label: Some("Instance Object"), description: Some("Show this object in place of particles"), sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_dependency\""), funcs: None, items: None, struct_type: Some("Object"), lib_overridable: Some(true), extra: &["struct_type(\"Object\")", "editable()", "overridable_library()", "label(\"Instance Object\")", "description(\"Show this object in place of particles\")", "update(\"rna_Particle_redo_dependency\")"] },
            PropDef { identifier: "boids", kind: "pointer", subtype: None, label: Some("Boid Settings"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("BoidSettings"), lib_overridable: Some(false), extra: &["struct_type(\"BoidSettings\")", "editable(false)", "label(\"Boid Settings\")"] },
            PropDef { identifier: "fluid", kind: "pointer", subtype: None, label: Some("SPH Fluid Settings"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("SPHFluidSettings"), lib_overridable: Some(false), extra: &["struct_type(\"SPHFluidSettings\")", "editable(false)", "label(\"SPH Fluid Settings\")"] },
            PropDef { identifier: "effector_weights", kind: "pointer", subtype: None, label: Some("Effector Weights"), description: None, sdna: None, sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: None, items: None, struct_type: Some("EffectorWeights"), lib_overridable: Some(true), extra: &["struct_type(\"EffectorWeights\")", "editable(false)", "overridable_library()", "label(\"Effector Weights\")"] },
            PropDef { identifier: "force_field_1", kind: "pointer", subtype: None, label: Some("Force Field 1"), description: None, sdna: Some("pd"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Particle_field1_get\""), items: None, struct_type: Some("FieldSettings"), lib_overridable: Some(true), extra: &["sdna(\"pd\")", "struct_type(\"FieldSettings\")", "funcs(\"rna_Particle_field1_get\")", "overridable_library()", "label(\"Force Field 1\")"] },
            PropDef { identifier: "force_field_2", kind: "pointer", subtype: None, label: Some("Force Field 2"), description: None, sdna: Some("pd2"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: None, funcs: Some("\"rna_Particle_field2_get\""), items: None, struct_type: Some("FieldSettings"), lib_overridable: Some(true), extra: &["sdna(\"pd2\")", "struct_type(\"FieldSettings\")", "funcs(\"rna_Particle_field2_get\")", "overridable_library()", "label(\"Force Field 2\")"] },
            PropDef { identifier: "twist", kind: "float", subtype: None, label: Some("Twist"), description: Some("Number of turns around parent along the strand"), sdna: None, sdna_flag: None, range: Some((-100000.0, 100000.0)), range_raw: Some("-100000.0f, 100000.0f"), soft_range: Some((-10.0, 10.0)), step: Some(0.1), precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(-100000.0f, 100000.0f)", "soft_range(-10.0f, 10.0f)", "step(0.1)", "label(\"Twist\")", "description(\"Number of turns around parent along the strand\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "use_twist_curve", kind: "bool", subtype: None, label: Some("Use Twist Curve"), description: Some("Use a curve to define twist"), sdna: Some("child_flag"), sdna_flag: Some("PART_CHILD_USE_TWIST_CURVE"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_ParticleSettings_use_twist_curve_update\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"child_flag\", PART_CHILD_USE_TWIST_CURVE)", "label(\"Use Twist Curve\")", "description(\"Use a curve to define twist\")", "update(\"rna_ParticleSettings_use_twist_curve_update\")"] },
            PropDef { identifier: "twist_curve", kind: "pointer", subtype: None, label: Some("Twist Curve"), description: Some("Curve defining twist"), sdna: Some("twistcurve"), sdna_flag: None, range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo_child\""), funcs: None, items: None, struct_type: Some("CurveMapping"), lib_overridable: Some(false), extra: &["sdna(\"twistcurve\")", "struct_type(\"CurveMapping\")", "editable(false)", "label(\"Twist Curve\")", "description(\"Curve defining twist\")", "update(\"rna_Particle_redo_child\")"] },
            PropDef { identifier: "use_close_tip", kind: "bool", subtype: None, label: Some("Close Tip"), description: Some("Set tip radius to zero"), sdna: Some("shape_flag"), sdna_flag: Some("PART_SHAPE_CLOSE_TIP"), range: None, range_raw: None, soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"shape_flag\", PART_SHAPE_CLOSE_TIP)", "label(\"Close Tip\")", "description(\"Set tip radius to zero\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "shape", kind: "float", subtype: Some("PROP_FACTOR"), label: Some("Shape"), description: Some("Strand shape parameter"), sdna: None, sdna_flag: None, range: Some((-1.0, 1.0)), range_raw: Some("-1.0f, 1.0f"), soft_range: None, step: None, precision: None, default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["range(-1.0f, 1.0f)", "label(\"Shape\")", "description(\"Strand shape parameter\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "root_radius", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Root Diameter"), description: Some("Strand diameter width at the root"), sdna: Some("rad_root"), sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: Some(2), default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rad_root\")", "range(0.0f, FLT_MAX)", "soft_range(0.0f, 10.0f)", "step(0.1)", "precision(2)", "label(\"Root Diameter\")", "description(\"Strand diameter width at the root\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "tip_radius", kind: "float", subtype: Some("PROP_DISTANCE"), label: Some("Tip Diameter"), description: Some("Strand diameter width at the tip"), sdna: Some("rad_tip"), sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: Some(2), default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rad_tip\")", "range(0.0f, FLT_MAX)", "soft_range(0.0f, 10.0f)", "step(0.1)", "precision(2)", "label(\"Tip Diameter\")", "description(\"Strand diameter width at the tip\")", "update(\"rna_Particle_redo\")"] },
            PropDef { identifier: "radius_scale", kind: "float", subtype: None, label: Some("Diameter Scale"), description: Some("Multiplier of diameter properties"), sdna: Some("rad_scale"), sdna_flag: None, range: Some((0.0, 3.4028235e+38)), range_raw: Some("0.0f, FLT_MAX"), soft_range: Some((0.0, 10.0)), step: Some(0.1), precision: Some(2), default_value: None, update: Some("\"rna_Particle_redo\""), funcs: None, items: None, struct_type: None, lib_overridable: Some(false), extra: &["sdna(\"rad_scale\")", "range(0.0f, FLT_MAX)", "soft_range(0.0f, 10.0f)", "step(0.1)", "precision(2)", "label(\"Diameter Scale\")", "description(\"Multiplier of diameter properties\")", "update(\"rna_Particle_redo\")"] },
        ],
        functions: &[
        ],
    },
];


// ---------------------------------------------------------------------------
// Hand-written accessor logic over local stand-ins for ParticleSettings,
// ParticleSystem, ParticleTarget, ParticleDupliWeight and hair keys.
// Depsgraph recalc tags are modelled as flag values / `ParticleUpdate`
// effects instead of being emitted into a real depsgraph.
// ---------------------------------------------------------------------------

/// Particle system types (`PART_*` in DNA_particle_types.h).
pub mod part_type {
    pub const EMITTER: i32 = 0;
    pub const HAIR: i32 = 2;
    pub const FLUID: i32 = 3;
    pub const FLUID_FLIP: i32 = 4;
    pub const FLUID_SPRAY: i32 = 5;
    pub const FLUID_BUBBLE: i32 = 6;
    pub const FLUID_FOAM: i32 = 7;
    pub const FLUID_TRACER: i32 = 8;
    pub const FLUID_SPRAYFOAM: i32 = 9;
    pub const FLUID_SPRAYBUBBLE: i32 = 10;
    pub const FLUID_FOAMBUBBLE: i32 = 11;
    pub const FLUID_SPRAYFOAMBUBBLE: i32 = 12;
}

/// Physics types.
pub mod part_phys {
    pub const NO: i32 = 0;
    pub const NEWTON: i32 = 1;
    pub const KEYED: i32 = 2;
    pub const BOIDS: i32 = 3;
    pub const FLUID: i32 = 4;
}

/// Emission source (`from`).
pub mod part_from {
    pub const VERT: i32 = 0;
    pub const FACE: i32 = 1;
    pub const VOLUME: i32 = 2;
}

/// Draw flags used by the accessors.
pub mod part_draw {
    pub const ABS_PATH_TIME: i32 = 1 << 5;
}

/// Child-particle curve flags.
pub mod part_child {
    pub const USE_CLUMP_CURVE: i32 = 1 << 1;
    pub const USE_ROUGH_CURVE: i32 = 1 << 2;
    pub const USE_TWIST_CURVE: i32 = 1 << 3;
}

/// Particle-system flags.
pub mod psys_flag {
    pub const HAIR_DYNAMICS: i32 = 1 << 2;
    pub const DELETE: i32 = 1 << 8;
    pub const EDITED: i32 = 1 << 11;
}

/// Particle-target flags.
pub mod ptarget_flag {
    pub const CURRENT: i32 = 1;
    pub const VALID: i32 = 2;
}

pub const PART_DUPLIW_CURRENT: i32 = 1;
pub const DMCACHE_NOTFOUND: i32 = -1;
pub const DMCACHE_ISCHILD: i32 = -2;
/// Frame range limits (`MAXFRAME`/`MINAFRAMEF`).
pub const MAXFRAMEF: f32 = 1_048_574.0;
pub const MINAFRAMEF: f32 = -1_048_574.0;
/// Number of vertex-group slots on a particle system.
pub const PSYS_VGROUP_COUNT: usize = 13;

/// Depsgraph recalc flags for particle systems (`ID_RECALC_PSYS_*`).
pub mod recalc {
    pub const REDO: i32 = 1 << 3;
    pub const RESET: i32 = 1 << 4;
    pub const CHILD: i32 = 1 << 5;
    pub const PHYS: i32 = 1 << 6;
}

/// Side effects the upstream update callbacks would trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleUpdate {
    /// Tag the owner for geometry recalculation with this psys flag.
    Recalc(i32),
    Relations,
    EditedNotifier,
    ModifierNotifier,
    /// `psys_check_group_weights` before a count redo.
    CheckGroupWeights,
    /// Allocate default boid settings (separate + flock rules).
    InitBoids,
    /// Allocate default SPH fluid settings.
    InitFluid,
    /// Initialise the named child curve mapping.
    InitClumpCurve,
    InitRoughCurve,
    InitTwistCurve,
    /// Create the hair-dynamics cloth modifier data.
    InitHairDynamicsCloth,
}

/// Escape a name for an RNA path string.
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

/// Make `name` unique within `existing` by appending `.001`, `.002`, ...
/// (the `BLI_uniquename` behaviour, without its length truncation).
pub fn unique_name(existing: &[String], name: &str) -> String {
    if !existing.iter().any(|e| e == name) {
        return name.to_string();
    }
    for i in 1..1000 {
        let candidate = format!("{name}.{i:03}");
        if !existing.iter().any(|e| e == &candidate) {
            return candidate;
        }
    }
    name.to_string()
}

/// Local model of the ParticleSettings fields the accessors touch.
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleSettings {
    pub name: String,
    pub part_type: i32,
    pub phystype: i32,
    pub from: i32,
    pub sta: f32,
    pub end: f32,
    pub lifetime: f32,
    pub timetweak: f32,
    pub normfac: f32,
    pub draw_line: [f32; 2],
    pub draw: i32,
    pub path_start: f32,
    pub path_end: f32,
    pub child_flag: i32,
    pub has_clump_curve: bool,
    pub has_rough_curve: bool,
    pub has_twist_curve: bool,
    pub has_boids: bool,
    pub has_fluid: bool,
    /// Material slot names of the owning object, for the material item
    /// function; `None` entries are empty slots.
    pub instance_weights: Vec<ParticleDupliWeight>,
    pub active_texture: Option<String>,
    pub textures: Vec<Option<String>>,
}

impl Default for ParticleSettings {
    fn default() -> Self {
        Self {
            name: String::new(),
            part_type: part_type::EMITTER,
            phystype: part_phys::NEWTON,
            from: part_from::FACE,
            sta: 1.0,
            end: 200.0,
            lifetime: 50.0,
            timetweak: 1.0,
            normfac: 0.0,
            draw_line: [0.0, 0.0],
            draw: 0,
            path_start: 0.0,
            path_end: 1.0,
            child_flag: 0,
            has_clump_curve: false,
            has_rough_curve: false,
            has_twist_curve: false,
            has_boids: false,
            has_fluid: false,
            instance_weights: Vec::new(),
            active_texture: None,
            textures: Vec::new(),
        }
    }
}

impl ParticleSettings {
    /// `frame_start` setter: pushes the end frame along when crossed and
    /// clamps to the minimum frame.
    pub fn set_frame_start(&mut self, mut value: f32) {
        if value > self.end {
            self.end = value;
        }
        if value < MINAFRAMEF {
            value = MINAFRAMEF;
        }
        self.sta = value;
    }

    /// `frame_end` setter: pulls the start frame along when crossed.
    pub fn set_frame_end(&mut self, value: f32) {
        if value < self.sta {
            self.sta = value;
        }
        self.end = value;
    }

    /// `timestep` is stored scaled by 1/0.04.
    pub fn timestep(&self) -> f32 {
        self.timetweak * 0.04
    }
    pub fn set_timestep(&mut self, value: f32) {
        self.timetweak = value / 0.04;
    }

    /// `hair_length` is stored as `normfac`, scaled by 1/4.
    pub fn hair_length(&self) -> f32 {
        self.normfac * 4.0
    }
    pub fn set_hair_length(&mut self, value: f32) {
        self.normfac = value / 4.0;
    }

    /// `line_length_tail` / `line_length_head` map to `draw_line[0/1]`.
    pub fn line_length_tail(&self) -> f32 {
        self.draw_line[0]
    }
    pub fn set_line_length_tail(&mut self, value: f32) {
        self.draw_line[0] = value;
    }
    pub fn line_length_head(&self) -> f32 {
        self.draw_line[1]
    }
    pub fn set_line_length_head(&mut self, value: f32) {
        self.draw_line[1] = value;
    }

    /// `use_absolute_path_time` update: converts path start/end between
    /// relative (0..1 of the particle lifetime window) and absolute
    /// frames, depending on the new flag state.
    pub fn abspathtime_update(&mut self) -> Vec<ParticleUpdate> {
        let delta = self.end + self.lifetime - self.sta;
        if self.draw & part_draw::ABS_PATH_TIME != 0 {
            self.path_start = self.sta + self.path_start * delta;
            self.path_end = self.sta + self.path_end * delta;
        } else {
            self.path_start = (self.path_start - self.sta) / delta;
            self.path_end = (self.path_end - self.sta) / delta;
        }
        particle_redo()
    }

    /// Dynamic range for `path_start`/`path_end`.
    pub fn path_start_end_range(&self) -> (f32, f32) {
        let absolute = self.draw & part_draw::ABS_PATH_TIME != 0;
        if self.part_type == part_type::HAIR {
            (0.0, if absolute { 100.0 } else { 1.0 })
        } else {
            (
                if absolute { self.sta } else { 0.0 },
                if absolute { MAXFRAMEF } else { 1.0 },
            )
        }
    }

    /// `is_fluid` getter: any of the fluid particle types.
    pub fn is_fluid(&self) -> bool {
        matches!(
            self.part_type,
            part_type::FLUID
                | part_type::FLUID_FLIP
                | part_type::FLUID_FOAM
                | part_type::FLUID_SPRAY
                | part_type::FLUID_BUBBLE
                | part_type::FLUID_TRACER
                | part_type::FLUID_SPRAYFOAM
                | part_type::FLUID_SPRAYBUBBLE
                | part_type::FLUID_FOAMBUBBLE
                | part_type::FLUID_SPRAYFOAMBUBBLE
        )
    }

    /// Curve-enable updates: initialise the mapping on first enable, then
    /// redo children.
    pub fn use_clump_curve_update(&mut self) -> Vec<ParticleUpdate> {
        let mut out = Vec::new();
        if self.child_flag & part_child::USE_CLUMP_CURVE != 0 && !self.has_clump_curve {
            self.has_clump_curve = true;
            out.push(ParticleUpdate::InitClumpCurve);
        }
        out.extend(particle_redo_child());
        out
    }
    pub fn use_roughness_curve_update(&mut self) -> Vec<ParticleUpdate> {
        let mut out = Vec::new();
        if self.child_flag & part_child::USE_ROUGH_CURVE != 0 && !self.has_rough_curve {
            self.has_rough_curve = true;
            out.push(ParticleUpdate::InitRoughCurve);
        }
        out.extend(particle_redo_child());
        out
    }
    pub fn use_twist_curve_update(&mut self) -> Vec<ParticleUpdate> {
        let mut out = Vec::new();
        if self.child_flag & part_child::USE_TWIST_CURVE != 0 && !self.has_twist_curve {
            self.has_twist_curve = true;
            out.push(ParticleUpdate::InitTwistCurve);
        }
        out.extend(particle_redo_child());
        out
    }

    /// Physics-type change: reset+physics recalc, allocating boid or SPH
    /// fluid settings on first use.
    pub fn change_physics_type(&mut self) -> Vec<ParticleUpdate> {
        let mut out = vec![
            ParticleUpdate::Recalc(recalc::RESET | recalc::PHYS),
            ParticleUpdate::EditedNotifier,
        ];
        if self.phystype == part_phys::BOIDS && !self.has_boids {
            self.has_boids = true;
            out.push(ParticleUpdate::InitBoids);
        } else if self.phystype == part_phys::FLUID && !self.has_fluid {
            self.has_fluid = true;
            out.push(ParticleUpdate::InitFluid);
        }
        out.push(ParticleUpdate::Relations);
        out
    }

    /// Active instance-weight index (first flagged current, else 0).
    pub fn active_dupliweight_index(&self) -> i32 {
        self.instance_weights
            .iter()
            .position(|dw| dw.flag & PART_DUPLIW_CURRENT != 0)
            .unwrap_or(0) as i32
    }
    pub fn set_active_dupliweight_index(&mut self, value: i32) {
        for (i, dw) in self.instance_weights.iter_mut().enumerate() {
            if i as i32 == value {
                dw.flag |= PART_DUPLIW_CURRENT;
            } else {
                dw.flag &= !PART_DUPLIW_CURRENT;
            }
        }
    }
    pub fn active_dupliweight_index_range(&self) -> (i32, i32) {
        (0, (self.instance_weights.len() as i32 - 1).max(0))
    }
    pub fn active_dupliweight(&self) -> Option<&ParticleDupliWeight> {
        self.instance_weights
            .iter()
            .find(|dw| dw.flag & PART_DUPLIW_CURRENT != 0)
    }
}

/// One instance-weight entry (ParticleDupliWeight).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParticleDupliWeight {
    pub object_name: Option<String>,
    pub count: i32,
    pub flag: i32,
}

impl ParticleDupliWeight {
    /// Display name: `"<object>: <count>"`, or `"No object"`.
    pub fn name(&self) -> String {
        match &self.object_name {
            Some(name) => format!("{name}: {}", self.count),
            None => "No object".to_string(),
        }
    }
}

/// Recalc effect builders mirroring the `particle_recalc` wrappers.
pub fn particle_redo() -> Vec<ParticleUpdate> {
    vec![ParticleUpdate::Recalc(recalc::REDO), ParticleUpdate::EditedNotifier]
}
pub fn particle_redo_dependency() -> Vec<ParticleUpdate> {
    let mut out = vec![ParticleUpdate::Relations];
    out.extend(particle_redo());
    out
}
pub fn particle_redo_count() -> Vec<ParticleUpdate> {
    let mut out = vec![ParticleUpdate::Relations, ParticleUpdate::CheckGroupWeights];
    out.extend(particle_redo());
    out
}
pub fn particle_reset() -> Vec<ParticleUpdate> {
    vec![ParticleUpdate::Recalc(recalc::RESET), ParticleUpdate::EditedNotifier]
}
pub fn particle_reset_dependency() -> Vec<ParticleUpdate> {
    let mut out = vec![ParticleUpdate::Relations];
    out.extend(particle_reset());
    out
}
pub fn particle_redo_child() -> Vec<ParticleUpdate> {
    vec![ParticleUpdate::Recalc(recalc::CHILD), ParticleUpdate::EditedNotifier]
}
pub fn particle_cloth_update() -> Vec<ParticleUpdate> {
    vec![ParticleUpdate::Recalc(0), ParticleUpdate::ModifierNotifier]
}

/// Type change: every system using these settings is reset; modelled as
/// the per-system effect list (the Main-wide search is the caller's job).
pub fn particle_change_type() -> Vec<ParticleUpdate> {
    vec![
        ParticleUpdate::Recalc(recalc::RESET),
        ParticleUpdate::EditedNotifier,
        ParticleUpdate::Relations,
    ]
}

/// Enum item filters keyed on the settings type.
pub fn particle_type_items(part_type_value: i32) -> &'static [EnumItem] {
    if part_type_value == part_type::HAIR || part_type_value == part_type::EMITTER {
        PART_TYPE_ITEMS
    } else {
        PART_FLUID_TYPE_ITEMS
    }
}
pub fn particle_from_items() -> &'static [EnumItem] {
    PART_FROM_ITEMS
}
pub fn particle_dist_items(part_type_value: i32) -> &'static [EnumItem] {
    if part_type_value == part_type::HAIR {
        PART_HAIR_DIST_ITEMS
    } else {
        PART_DIST_ITEMS
    }
}
pub fn particle_draw_as_items(part_type_value: i32) -> &'static [EnumItem] {
    if part_type_value == part_type::HAIR {
        PART_HAIR_DRAW_AS_ITEMS
    } else {
        PART_DRAW_AS_ITEMS
    }
}
pub fn particle_ren_as_items(part_type_value: i32) -> &'static [EnumItem] {
    if part_type_value == part_type::HAIR {
        PART_HAIR_REN_AS_ITEMS
    } else {
        PART_REN_AS_ITEMS
    }
}

/// Material-slot enum items for the `material` property: 1-based slot
/// values named after the slot material, `"Default Material"` for empty
/// slots, and a single default item when there are no slots.
pub fn particle_material_items(slots: &[Option<String>]) -> Vec<(i32, String)> {
    if slots.is_empty() {
        return vec![(1, "Default Material".to_string())];
    }
    slots
        .iter()
        .enumerate()
        .map(|(i, slot)| {
            (
                (i + 1) as i32,
                slot.clone().unwrap_or_else(|| "Default Material".to_string()),
            )
        })
        .collect()
}

/// One particle target.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParticleTarget {
    /// Name of the target object; `None` means the owning object.
    pub object_name: Option<String>,
    /// 1-based particle-system index on the target object.
    pub psys: i32,
    pub flag: i32,
}

impl ParticleTarget {
    /// Recompute the valid flag from whether the referenced system exists
    /// (`system_count` systems on the target object), as the reset update
    /// does before tagging the owner for reset.
    pub fn reset(&mut self, system_count: usize) -> Vec<ParticleUpdate> {
        let exists = self.psys >= 1 && (self.psys as usize) <= system_count;
        if exists {
            self.flag |= ptarget_flag::VALID;
        } else {
            self.flag &= !ptarget_flag::VALID;
        }
        vec![
            ParticleUpdate::Recalc(recalc::RESET),
            ParticleUpdate::Relations,
            ParticleUpdate::EditedNotifier,
        ]
    }

    pub fn redo(&self) -> Vec<ParticleUpdate> {
        vec![ParticleUpdate::Recalc(recalc::REDO), ParticleUpdate::EditedNotifier]
    }

    /// Display name: `"<object>: <system>"`, `"<system>"` for the owning
    /// object, or `"Invalid target!"` when not valid / not found.
    pub fn name(&self, system_names: &[String]) -> String {
        if self.flag & ptarget_flag::VALID != 0 && self.psys >= 1 {
            if let Some(sys) = system_names.get((self.psys - 1) as usize) {
                return match &self.object_name {
                    Some(ob) => format!("{ob}: {sys}"),
                    None => sys.clone(),
                };
            }
        }
        "Invalid target!".to_string()
    }
}

/// Local model of a ParticleSystem.
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleSystem {
    pub name: String,
    pub flag: i32,
    pub recalc: i32,
    /// Settings type of the assigned settings, `None` when unassigned.
    pub settings_type: Option<i32>,
    pub targets: Vec<ParticleTarget>,
    /// 1-based vertex-group indices per slot (0 = none).
    pub vgroup: [i16; PSYS_VGROUP_COUNT],
    pub point_cache_count: usize,
    pub has_cloth: bool,
    pub edited: bool,
    pub pointcache_edited: bool,
}

impl Default for ParticleSystem {
    fn default() -> Self {
        Self {
            name: String::new(),
            flag: 0,
            recalc: 0,
            settings_type: None,
            targets: Vec::new(),
            vgroup: [0; PSYS_VGROUP_COUNT],
            point_cache_count: 1,
            has_cloth: false,
            edited: false,
            pointcache_edited: false,
        }
    }
}

impl ParticleSystem {
    /// Name setter: copies then uniquifies against sibling systems.
    pub fn set_name(&mut self, siblings: &[String], value: &str) {
        self.name = unique_name(siblings, value);
    }

    /// RNA path: `particle_systems["<escaped name>"]`.
    pub fn path(&self) -> String {
        format!("particle_systems[\"{}\"]", escape_name(&self.name))
    }

    /// Assign settings; returns whether the type changed (which upstream
    /// triggers `psys_changed_type`).
    pub fn set_settings(&mut self, new_type: Option<i32>) -> bool {
        let old_type = self.settings_type.unwrap_or(0);
        self.settings_type = new_type;
        match new_type {
            Some(t) => old_type != t,
            None => false,
        }
    }

    pub fn active_target_index(&self) -> i32 {
        self.targets
            .iter()
            .position(|t| t.flag & ptarget_flag::CURRENT != 0)
            .unwrap_or(0) as i32
    }
    pub fn set_active_target_index(&mut self, value: i32) {
        for (i, t) in self.targets.iter_mut().enumerate() {
            if i as i32 == value {
                t.flag |= ptarget_flag::CURRENT;
            } else {
                t.flag &= !ptarget_flag::CURRENT;
            }
        }
    }
    pub fn active_target_index_range(&self) -> (i32, i32) {
        (0, (self.targets.len() as i32 - 1).max(0))
    }
    pub fn active_target(&self) -> Option<&ParticleTarget> {
        self.targets
            .iter()
            .find(|t| t.flag & ptarget_flag::CURRENT != 0)
    }

    /// `use_multiple_caches`: more than one point cache in the list.
    pub fn multiple_caches(&self) -> bool {
        self.point_cache_count > 1
    }

    /// `is_edited`: hair systems consult the edited flag/edit data, other
    /// systems the point-cache edit data.
    pub fn is_edited(&self) -> bool {
        if self.settings_type == Some(part_type::HAIR) {
            self.flag & psys_flag::EDITED != 0 || self.edited
        } else {
            self.pointcache_edited
        }
    }

    /// Hair-dynamics update: create cloth data on first enable and redo.
    pub fn hair_dynamics_update(&mut self) -> Vec<ParticleUpdate> {
        let mut out = Vec::new();
        if !self.has_cloth {
            self.has_cloth = true;
            out.push(ParticleUpdate::InitHairDynamicsCloth);
            out.extend(particle_redo());
        } else {
            out.push(ParticleUpdate::EditedNotifier);
        }
        out.push(ParticleUpdate::Recalc(0));
        out.push(ParticleUpdate::Relations);
        out
    }

    /// Vertex-group name slot get (slots 0..13).
    pub fn vgroup_name_get(&self, groups: &[String], index: usize) -> String {
        if index >= PSYS_VGROUP_COUNT {
            return String::new();
        }
        let slot = self.vgroup[index];
        if slot > 0 {
            groups.get((slot - 1) as usize).cloned().unwrap_or_default()
        } else {
            String::new()
        }
    }

    /// Vertex-group name slot set: empty clears, unknown names are ignored.
    pub fn vgroup_name_set(&mut self, groups: &[String], index: usize, value: &str) {
        if index >= PSYS_VGROUP_COUNT {
            return;
        }
        if value.is_empty() {
            self.vgroup[index] = 0;
        } else if let Some(pos) = groups.iter().position(|g| g == value) {
            self.vgroup[index] = (pos + 1) as i16;
        }
    }
}

/// Find which system (by index) owns a target, given each system's target
/// counts in order — the list walk behind `rna_particle_system_for_target`.
pub fn system_for_target(target_counts: &[usize], target_index: usize) -> Option<usize> {
    let mut seen = 0usize;
    for (i, count) in target_counts.iter().enumerate() {
        if target_index < seen + count {
            return Some(i);
        }
        seen += count;
    }
    None
}

/// 4x4 matrix in Blender column-major layout (`m[col][row]`).
pub type Mat4 = [[f32; 4]; 4];

pub fn mat4_identity() -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i][i] = 1.0;
    }
    m
}

pub fn mat4_mul_point(m: &Mat4, v: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0; 3];
    for row in 0..3 {
        out[row] = m[0][row] * v[0] + m[1][row] * v[1] + m[2][row] * v[2] + m[3][row];
    }
    out
}

/// Invert a 4x4 matrix (Gauss-Jordan); `None` when singular.
pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    // Work in row-major augmented form.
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

/// One hair key plus the transform context its object-space accessors need.
/// When hair dynamics produced an output mesh, positions come from
/// `hair_out_positions` directly; otherwise the hair-to-object matrix is
/// applied to the stored coordinate.
#[derive(Debug, Clone, PartialEq)]
pub struct HairKeyAccess {
    pub co: [f32; 3],
    pub hair_to_object: Option<Mat4>,
    pub hair_out_positions: Option<Vec<[f32; 3]>>,
    pub hair_index: usize,
    pub key_index: usize,
}

impl HairKeyAccess {
    /// `location_object` / `co_object` getter. Without a located particle
    /// (no matrix and no output mesh) the result is the zero vector.
    pub fn location_object_get(&self) -> [f32; 3] {
        if let Some(positions) = &self.hair_out_positions {
            return positions
                .get(self.hair_index + self.key_index)
                .copied()
                .unwrap_or([0.0; 3]);
        }
        match &self.hair_to_object {
            Some(m) => mat4_mul_point(m, self.co),
            None => [0.0; 3],
        }
    }

    /// Object-space setter. Returns the effects to emit; the caller marks
    /// the system edited (the `co_object` function variant does, the plain
    /// property setter zeroes the key when no particle is found).
    pub fn location_object_set(&mut self, value: [f32; 3], zero_when_unlocated: bool) -> bool {
        if let Some(positions) = &mut self.hair_out_positions {
            let idx = self.hair_index + self.key_index;
            if idx < positions.len() {
                positions[idx] = value;
                return true;
            }
            return false;
        }
        match &self.hair_to_object {
            Some(m) => match mat4_invert(m) {
                Some(inv) => {
                    self.co = mat4_mul_point(&inv, value);
                    true
                }
                None => false,
            },
            None => {
                if zero_when_unlocated {
                    self.co = [0.0; 3];
                }
                false
            }
        }
    }
}

/// Index of a hair key within its particle, checking the evaluated
/// particle's key range first and then the original's (modelled as
/// `(start, count)` ranges over a flat key array).
pub fn hair_key_index_get(
    key: usize,
    evaluated: (usize, usize),
    original: (usize, usize),
) -> i32 {
    if key >= evaluated.0 && key < evaluated.0 + evaluated.1 {
        return (key - evaluated.0) as i32;
    }
    if key >= original.0 && key < original.0 + original.1 {
        return (key - original.0) as i32;
    }
    -1
}

/// `uv_on_emitter` preconditions and face selection. Returns the face index
/// to interpolate on, or the upstream error message. The UV interpolation
/// itself needs the evaluated mesh and is named in STATUS.
pub fn uv_on_emitter_face(
    has_final_mesh: bool,
    has_uv_map: bool,
    from: i32,
    num: i32,
    num_dmcache: i32,
    totface: i32,
) -> Result<Option<i32>, &'static str> {
    if !has_final_mesh {
        return Err("uv_on_emitter() requires a modifier from an evaluated object");
    }
    if !has_uv_map {
        return Err("Mesh has no UV data");
    }
    let mut face = num_dmcache;
    if face == DMCACHE_NOTFOUND || face == DMCACHE_ISCHILD {
        if num < totface {
            face = num;
        }
    }
    if (from == part_from::FACE || from == part_from::VOLUME)
        && face != DMCACHE_NOTFOUND
        && face != DMCACHE_ISCHILD
    {
        Ok(Some(face))
    } else {
        Ok(None)
    }
}

/// SPH fluid settings path: only valid on particle-settings owners.
pub fn sph_fluid_settings_path(owner_is_particle_settings: bool, is_fluid_slot: bool) -> Option<&'static str> {
    if owner_is_particle_settings && is_fluid_slot {
        Some("fluid")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structs_present() {
        for name in [
            "ParticleHairKey",
            "ParticleKey",
            "ChildParticle",
            "Particle",
            "ParticleDupliWeight",
            "SPHFluidSettings",
            "ParticleSettingsTextureSlot",
            "ParticleSettings",
            "ParticleTarget",
            "ParticleSystem",
        ] {
            assert!(find_struct(name).is_some(), "{name}");
        }
        let ps = find_struct("ParticleSettings").unwrap();
        assert!(ps.properties.len() > 150);
        assert_eq!(ps.property("type").unwrap().funcs.is_some(), true);
    }

    #[test]
    fn frame_start_end_clipping() {
        let mut s = ParticleSettings::default();
        s.set_frame_start(300.0);
        assert_eq!((s.sta, s.end), (300.0, 300.0));
        s.set_frame_end(10.0);
        assert_eq!((s.sta, s.end), (10.0, 10.0));
        s.set_frame_start(-2_000_000.0);
        assert_eq!(s.sta, MINAFRAMEF);
    }

    #[test]
    fn scaled_accessors_round_trip() {
        let mut s = ParticleSettings::default();
        s.set_timestep(0.08);
        assert!((s.timestep() - 0.08).abs() < 1e-6);
        s.set_hair_length(2.0);
        assert!((s.hair_length() - 2.0).abs() < 1e-6);
        s.set_line_length_tail(0.3);
        s.set_line_length_head(0.7);
        assert_eq!(s.draw_line, [0.3, 0.7]);
    }

    #[test]
    fn absolute_path_time_conversion() {
        let mut s = ParticleSettings {
            sta: 1.0,
            end: 101.0,
            lifetime: 0.0,
            path_start: 0.5,
            path_end: 1.0,
            draw: part_draw::ABS_PATH_TIME,
            ..Default::default()
        };
        s.abspathtime_update();
        assert_eq!((s.path_start, s.path_end), (51.0, 101.0));
        s.draw = 0;
        s.abspathtime_update();
        assert_eq!((s.path_start, s.path_end), (0.5, 1.0));
        assert_eq!(s.path_start_end_range(), (0.0, 1.0));
    }

    #[test]
    fn item_filters_and_material_items() {
        assert_eq!(particle_type_items(part_type::HAIR), PART_TYPE_ITEMS);
        assert_eq!(particle_type_items(part_type::FLUID_FLIP), PART_FLUID_TYPE_ITEMS);
        assert_eq!(particle_dist_items(part_type::HAIR), PART_HAIR_DIST_ITEMS);
        assert_eq!(
            particle_material_items(&[Some("Mat".into()), None]),
            vec![(1, "Mat".to_string()), (2, "Default Material".to_string())]
        );
        assert_eq!(particle_material_items(&[]), vec![(1, "Default Material".to_string())]);
    }

    #[test]
    fn target_validity_and_name() {
        let mut t = ParticleTarget {
            object_name: Some("Emitter".into()),
            psys: 2,
            flag: 0,
        };
        t.reset(1);
        assert_eq!(t.flag & ptarget_flag::VALID, 0);
        assert_eq!(t.name(&["A".into(), "B".into()]), "Invalid target!");
        t.reset(2);
        assert_eq!(t.name(&["A".into(), "B".into()]), "Emitter: B");
    }

    #[test]
    fn system_name_vgroups_and_active_target() {
        let mut ps = ParticleSystem::default();
        ps.set_name(&["ParticleSystem".into()], "ParticleSystem");
        assert_eq!(ps.name, "ParticleSystem.001");
        assert_eq!(ps.path(), "particle_systems[\"ParticleSystem.001\"]");
        let groups = vec!["Density".to_string()];
        ps.vgroup_name_set(&groups, 0, "Density");
        assert_eq!(ps.vgroup_name_get(&groups, 0), "Density");
        ps.vgroup_name_set(&groups, 0, "Missing");
        assert_eq!(ps.vgroup_name_get(&groups, 0), "Density");
        ps.vgroup_name_set(&groups, 0, "");
        assert_eq!(ps.vgroup_name_get(&groups, 0), "");
        ps.targets = vec![ParticleTarget::default(), ParticleTarget::default()];
        ps.set_active_target_index(1);
        assert_eq!(ps.active_target_index(), 1);
        assert_eq!(ps.active_target_index_range(), (0, 1));
    }

    #[test]
    fn hair_key_object_space_round_trip() {
        let mut m = mat4_identity();
        m[3][0] = 10.0;
        let mut hk = HairKeyAccess {
            co: [1.0, 2.0, 3.0],
            hair_to_object: Some(m),
            hair_out_positions: None,
            hair_index: 0,
            key_index: 0,
        };
        assert_eq!(hk.location_object_get(), [11.0, 2.0, 3.0]);
        assert!(hk.location_object_set([12.0, 2.0, 3.0], true));
        assert_eq!(hk.co, [2.0, 2.0, 3.0]);
        assert_eq!(hair_key_index_get(5, (0, 3), (4, 3)), 1);
        assert_eq!(hair_key_index_get(9, (0, 3), (4, 3)), -1);
    }

    #[test]
    fn physics_change_allocates_once() {
        let mut s = ParticleSettings {
            phystype: part_phys::BOIDS,
            ..Default::default()
        };
        assert!(s.change_physics_type().contains(&ParticleUpdate::InitBoids));
        assert!(!s.change_physics_type().contains(&ParticleUpdate::InitBoids));
        assert!(s.is_fluid() == false);
        s.part_type = part_type::FLUID_FOAM;
        assert!(s.is_fluid());
    }
}
