// Rust port of upstream Blender file `source/blender/makesrna/intern/rna_world.cc`.
//
// World data-block with nested WorldLighting and WorldMistSettings views, mist falloff and probe-resolution enums, sun-shadow settings and the deprecated use_nodes property.
//
// Upstream commit: 7d892b4e. Write-only conversion phase: this file is
// self-contained, neighbouring types are duplicated locally, and module
// wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_world.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 365;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: depsgraph tagging and notifier delivery modelled as recorded events; lightgroup membership storage and node-tree pointer belong to their own systems; RNA runtime registration not wired";

// ---------------------------------------------------------------------------
// Local stand-in model of the RNA definition surface.
//
// The upstream file registers structs, properties and functions with the
// RNA builder API. Until the real RNA runtime is wired up (a later phase),
// those registrations are represented here as plain data tables plus the
// accessor behaviour that operates on local DNA stand-in structs below.
// Builder calls that do not map onto a named field are kept verbatim in
// `flags` (for example `editable(false)` or `never_null`), so no part of a
// definition is silently dropped.
// ---------------------------------------------------------------------------

/// One `add_struct` registration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructDef {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA struct this RNA struct is backed by, when declared.
    pub sdna: Option<&'static str>,
    /// Nested-struct declaration arguments, when declared.
    pub nested: Option<&'static str>,
    pub icon: Option<&'static str>,
    /// Remaining builder calls, in declaration order.
    pub flags: &'static [&'static str],
}

/// One property definition, or one function parameter (same builder shape).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// Builder kind without the `add_` prefix: `bool`, `float`, `enum`, ...
    pub kind: &'static str,
    /// Extra builder arguments after the identifier (subtype, array length).
    pub extra_args: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// SDNA member (and optional flag) the property maps onto.
    pub sdna: Option<&'static str>,
    pub range: Option<(&'static str, &'static str)>,
    pub soft_range: Option<(&'static str, &'static str)>,
    pub step: Option<&'static str>,
    pub precision: Option<&'static str>,
    pub default_value: Option<&'static str>,
    /// Name of the enum item table, when the property is an enum.
    pub enum_items: Option<&'static str>,
    /// Getter/setter/item-function callback names, in builder order.
    pub funcs: &'static [&'static str],
    pub update: Option<&'static str>,
    pub struct_type: Option<&'static str>,
    /// Remaining builder calls, in declaration order.
    pub flags: &'static [&'static str],
}

impl PropertyDef {
    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
    /// `editable(false)` in the builder chain makes a property read-only.
    pub fn is_editable(&self) -> bool {
        !self.has_flag("editable(false)")
    }
    pub fn is_required(&self) -> bool {
        self.has_flag("required")
    }
    pub fn is_function_return(&self) -> bool {
        self.has_flag("function_return") || self.has_flag("function_output")
    }
    pub fn is_animatable(&self) -> bool {
        !self.has_flag("animatable(false)")
    }
    /// Parse a declared hard range bound. Symbolic bounds such as
    /// `FLT_MAX` map to the corresponding float extreme; anything else
    /// unparseable yields `None` rather than a guessed number.
    pub fn range_bounds(&self) -> Option<(f64, f64)> {
        let (lo, hi) = self.range?;
        Some((parse_bound(lo)?, parse_bound(hi)?))
    }
    /// Clamp `value` into the declared hard range, if one is parseable.
    pub fn clamp_to_range(&self, value: f64) -> f64 {
        match self.range_bounds() {
            Some((lo, hi)) => value.clamp(lo, hi),
            None => value,
        }
    }
}

fn parse_bound(text: &str) -> Option<f64> {
    let t = text.trim().trim_end_matches('f');
    match t {
        "FLT_MAX" => Some(f32::MAX as f64),
        "-FLT_MAX" => Some(f32::MIN as f64),
        "INT_MAX" | "float(INT_MAX)" => Some(i32::MAX as f64),
        "INT_MIN" | "float(INT_MIN)" => Some(i32::MIN as f64),
        _ => {
            if let Some(inner) = t
                .strip_prefix("DEG2RADF(")
                .and_then(|s| s.strip_suffix(')'))
            {
                return inner
                    .trim()
                    .trim_end_matches('f')
                    .parse::<f64>()
                    .ok()
                    .map(|deg| deg.to_radians());
            }
            t.parse::<f64>().ok()
        }
    }
}

/// One `add_function` registration with its parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// Name of the C callback the function dispatches to.
    pub callback: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub parameters: &'static [PropertyDef],
}

impl FunctionDef {
    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }
    pub fn parameter(&self, identifier: &str) -> Option<&'static PropertyDef> {
        self.parameters.iter().find(|p| p.identifier == identifier)
    }
    /// Parameters the caller must supply (not returns, not optional).
    pub fn required_parameters(&self) -> impl Iterator<Item = &'static PropertyDef> {
        self.parameters
            .iter()
            .filter(|p| p.is_required() && !p.is_function_return())
    }
    pub fn return_parameter(&self) -> Option<&'static PropertyDef> {
        self.parameters.iter().find(|p| p.is_function_return())
    }
}

/// One enum item. `value` is resolved from the DNA/RNA headers;
/// `value_expr` keeps the original constant name for traceability.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: Option<i64>,
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCT_DEFS.iter().find(|s| s.name == name)
}

pub fn properties_of<'a>(struct_name: &'a str) -> impl Iterator<Item = &'static PropertyDef> + 'a {
    PROPERTY_DEFS
        .iter()
        .filter(move |p| p.struct_name == struct_name)
}

pub fn find_property(struct_name: &str, identifier: &str) -> Option<&'static PropertyDef> {
    PROPERTY_DEFS
        .iter()
        .find(|p| p.struct_name == struct_name && p.identifier == identifier)
}

pub fn find_function(struct_name: &str, identifier: &str) -> Option<&'static FunctionDef> {
    FUNCTION_DEFS
        .iter()
        .find(|f| f.struct_name == struct_name && f.identifier == identifier)
}

pub fn enum_item_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|item| item.identifier == identifier)
}

pub fn enum_item_by_value<'a>(items: &'a [EnumItem], value: i64) -> Option<&'a EnumItem> {
    items.iter().find(|item| item.value == Some(value))
}

/// Truncate to at most `max_bytes` including the NUL terminator, without
/// splitting a UTF-8 sequence. Mirrors the fixed-buffer string copies the
/// runtime callbacks use for `bl_idname`-style fields.
pub fn truncate_utf8(value: &str, max_bytes: usize) -> String {
    if max_bytes == 0 {
        return String::new();
    }
    let limit = max_bytes - 1;
    if value.len() <= limit {
        return value.to_string();
    }
    let mut end = limit;
    while end > 0 && !value.is_char_boundary(end) {
        end -= 1;
    }
    value[..end].to_string()
}

/// Set or clear `flag` in a bitfield according to `test`.
pub fn set_flag_from_test(bits: &mut i32, test: bool, flag: i32) {
    if test {
        *bits |= flag;
    } else {
        *bits &= !flag;
    }
}


// ---------------------------------------------------------------------------
// Registered definitions (struct/property/function tables and enum items).
// ---------------------------------------------------------------------------

pub static STRUCT_DEFS: &[StructDef] = &[
    StructDef { name: "WorldLighting", parent: None, label: "Lighting", description: "Lighting for a World data-block", sdna: Some("World"), nested: Some("brna, World"), icon: None, flags: &[] },
    StructDef { name: "WorldMistSettings", parent: None, label: "World Mist", description: "Mist settings for a World data-block", sdna: Some("World"), nested: Some("brna, World"), icon: None, flags: &[] },
    StructDef { name: "World", parent: Some("ID"), label: "World", description: "World data-block describing the environment and ambient lighting of a scene", sdna: None, nested: None, icon: Some("ICON_WORLD_DATA"), flags: &[] },
];

pub static PROPERTY_DEFS: &[PropertyDef] = &[
    PropertyDef { struct_name: "WorldLighting", identifier: "ao_factor", kind: "float", extra_args: "PROP_FACTOR", label: "Factor", description: "Factor for ambient occlusion blending", sdna: Some("aoenergy"), range: Some(("0", "float(INT_MAX)")), soft_range: Some(("0", "1")), step: Some("0.1"), precision: Some("2"), default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WorldLighting", identifier: "distance", kind: "float", extra_args: "PROP_DISTANCE", label: "Distance", description: "Length of rays, defines how far away other faces give occlusion effect", sdna: Some("aodist"), range: Some(("0", "FLT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WorldMistSettings", identifier: "use_mist", kind: "bool", extra_args: "", label: "Use Mist", description: "Occlude objects with the environment color as they are further away", sdna: Some("mode, WO_MIST"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WorldMistSettings", identifier: "intensity", kind: "float", extra_args: "", label: "Minimum", description: "Overall minimum intensity of the mist effect", sdna: Some("misi"), range: Some(("0", "1")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WorldMistSettings", identifier: "start", kind: "float", extra_args: "PROP_DISTANCE", label: "Start", description: "Starting distance of the mist, measured from the camera", sdna: Some("miststa"), range: Some(("0", "FLT_MAX")), soft_range: Some(("0", "10000")), step: None, precision: Some("2"), default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WorldMistSettings", identifier: "depth", kind: "float", extra_args: "PROP_DISTANCE", label: "Depth", description: "Distance over which the mist effect fades in", sdna: Some("mistdist"), range: Some(("0", "FLT_MAX")), soft_range: Some(("0", "10000")), step: None, precision: Some("2"), default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WorldMistSettings", identifier: "height", kind: "float", extra_args: "PROP_DISTANCE", label: "Height", description: "Control how much mist density decreases with height", sdna: Some("misthi"), range: Some(("0", "100")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "WorldMistSettings", identifier: "falloff", kind: "enum", extra_args: "", label: "Falloff", description: "Type of transition used to fade mist", sdna: Some("mistype"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("falloff_items"), funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "World", identifier: "use_eevee_finite_volume", kind: "bool", extra_args: "", label: "Finite Volume", description: "The world's volume used to be rendered by EEVEE Legacy. Conversion is needed for it to render properly.", sdna: Some("flag, WO_USE_EEVEE_FINITE_VOLUME"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["animatable(false)"] },
    PropertyDef { struct_name: "World", identifier: "color", kind: "float_array", extra_args: "3, PROP_COLOR", label: "Color", description: "Color of the background", sdna: Some("horr"), range: None, soft_range: None, step: None, precision: None, default_value: Some("default_world_color"), enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "World", identifier: "light_settings", kind: "pointer", extra_args: "", label: "Lighting", description: "World lighting settings", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_World_lighting_get"], update: None, struct_type: Some("WorldLighting"), flags: &["never_null"] },
    PropertyDef { struct_name: "World", identifier: "mist_settings", kind: "pointer", extra_args: "", label: "Mist", description: "World mist settings", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_World_mist_get"], update: None, struct_type: Some("WorldMistSettings"), flags: &["never_null"] },
    PropertyDef { struct_name: "World", identifier: "node_tree", kind: "pointer", extra_args: "", label: "Node Tree", description: "Node tree for node based worlds", sdna: Some("nodetree"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["no_ownership(false)", "overridable_library"] },
    PropertyDef { struct_name: "World", identifier: "use_nodes", kind: "bool", extra_args: "", label: "Use Nodes", description: "Use shader nodes to render the world", sdna: Some("use_nodes, 1"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_World_use_nodes_get", "rna_World_use_nodes_set"], update: None, struct_type: None, flags: &["animatable(false)", "context_update", "deprecated(\"Unused but kept for compatibility reasons. Setting the property \"\n          \"has no effect, and getting it always returns True.\", 500, 600)"] },
    PropertyDef { struct_name: "World", identifier: "lightgroup", kind: "string", extra_args: "", label: "Lightgroup", description: "Lightgroup that the world belongs to", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &["rna_World_lightgroup_get", "rna_World_lightgroup_length", "rna_World_lightgroup_set"], update: Some("rna_World_draw_update"), struct_type: None, flags: &["editable"] },
    PropertyDef { struct_name: "World", identifier: "probe_resolution", kind: "enum", extra_args: "", label: "Resolution", description: "Resolution when baked to a texture", sdna: Some("probe_resolution"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: Some("world_probe_resolution_items"), funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "World", identifier: "sun_threshold", kind: "float", extra_args: "", label: "Sun Threshold", description: "If non-zero, the maximum value for world contribution that will be recorded inside the world light probe. The excess contribution is converted to a sun light. This reduces the light bleeding caused by very bright light sources.", sdna: None, range: Some(("0.0f", "FLT_MAX")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "World", identifier: "sun_angle", kind: "float", extra_args: "PROP_ANGLE", label: "Sun Angle", description: "Angular diameter of the Sun as seen from the Earth", sdna: None, range: Some(("DEG2RADF(0.0f)", "DEG2RADF(180.0f)")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "World", identifier: "use_sun_shadow", kind: "bool", extra_args: "", label: "Use Shadow", description: "Enable sun shadow casting", sdna: Some("flag, WO_USE_SUN_SHADOW"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &[] },
    PropertyDef { struct_name: "World", identifier: "sun_shadow_maximum_resolution", kind: "float", extra_args: "PROP_DISTANCE", label: "Shadows Resolution Limit", description: "Maximum size of a shadow map pixel. Higher values use less memory at the cost of shadow quality.", sdna: None, range: Some(("0.0f", "FLT_MAX")), soft_range: Some(("0.0001f", "0.020f")), step: Some("0.05f"), precision: Some("4"), default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &["overridable_library"] },
    PropertyDef { struct_name: "World", identifier: "sun_shadow_filter_radius", kind: "float", extra_args: "", label: "Shadow Filter Radius", description: "Blur shadow aliasing using Percentage Closer Filtering", sdna: None, range: Some(("0.0f", "FLT_MAX")), soft_range: Some(("0.0f", "5.0f")), step: Some("1.0f"), precision: Some("2"), default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &["overridable_library"] },
    PropertyDef { struct_name: "World", identifier: "use_sun_shadow_jitter", kind: "bool", extra_args: "", label: "Shadow Jitter", description: "Enable jittered soft shadows to increase shadow precision (disabled in viewport unless enabled in the render settings). Has a high performance impact.", sdna: Some("flag, WO_USE_SUN_SHADOW_JITTER"), range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &["overridable_library"] },
    PropertyDef { struct_name: "World", identifier: "sun_shadow_jitter_overblur", kind: "float", extra_args: "PROP_PERCENTAGE", label: "Shadow Jitter Overblur", description: "Apply shadow tracing to each jittered sample to reduce under-sampling artifacts", sdna: None, range: Some(("0.0f", "100.0f")), soft_range: Some(("0.0f", "20.0f")), step: None, precision: Some("0"), default_value: None, enum_items: None, funcs: &[], update: Some("rna_World_draw_update"), struct_type: None, flags: &["overridable_library"] },
];

pub static FUNCTION_DEFS: &[FunctionDef] = &[
];

/// Enum items from `world_probe_resolution_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_WORLD_PROBE_RESOLUTION_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(7), value_expr: "LIGHT_PROBE_RESOLUTION_128", identifier: "128", icon: "0", name: "128", description: "" },
    EnumItem { value: Some(8), value_expr: "LIGHT_PROBE_RESOLUTION_256", identifier: "256", icon: "0", name: "256", description: "" },
    EnumItem { value: Some(9), value_expr: "LIGHT_PROBE_RESOLUTION_512", identifier: "512", icon: "0", name: "512", description: "" },
    EnumItem { value: Some(10), value_expr: "LIGHT_PROBE_RESOLUTION_1024", identifier: "1024", icon: "0", name: "1024", description: "" },
    EnumItem { value: Some(11), value_expr: "LIGHT_PROBE_RESOLUTION_2048", identifier: "2048", icon: "0", name: "2048", description: "" },
    EnumItem { value: Some(12), value_expr: "LIGHT_PROBE_RESOLUTION_4096", identifier: "4096", icon: "0", name: "4096", description: "" },
];

/// Enum items from `falloff_items` (value resolved from DNA/RNA headers where possible).
pub static ENUM_FALLOFF_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "WO_MIST_QUADRATIC", identifier: "QUADRATIC", icon: "0", name: "Quadratic", description: "Use quadratic progression" },
    EnumItem { value: Some(1), value_expr: "WO_MIST_LINEAR", identifier: "LINEAR", icon: "0", name: "Linear", description: "Use linear progression" },
    EnumItem { value: Some(2), value_expr: "WO_MIST_INVERSE_QUADRATIC", identifier: "INVERSE_QUADRATIC", icon: "0", name: "Inverse Quadratic", description: "Use inverse quadratic progression" },
];

// ---------------------------------------------------------------------------
// Runtime behaviour over a local `World` DNA stand-in.
// ---------------------------------------------------------------------------

/// `World.mode` bit: mist is enabled (DNA_world_types.h).
pub const WO_MIST: i16 = 1 << 0;
/// `World.flag` bits (DNA_world_types.h).
pub const WO_USE_EEVEE_FINITE_VOLUME: i16 = 1 << 3;
pub const WO_USE_SUN_SHADOW: i16 = 1 << 4;
pub const WO_USE_SUN_SHADOW_JITTER: i16 = 1 << 5;

/// Notifier kinds the update callbacks raise. The real values belong to the
/// window-manager notifier system; here they are named events so callers
/// (and tests) can observe exactly which notifications a change produces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldNotifier {
    /// World data changed (depsgraph tag + world notifier).
    World,
    /// World draw data changed.
    WorldDraw,
    /// Object draw data changed (raised alongside `WorldDraw`).
    ObjectDraw,
}

/// Local stand-in for the `World` DNA struct, holding every field the RNA
/// properties in this file read or write.
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    pub name: String,
    pub mode: i16,
    pub flag: i16,
    pub aoenergy: f32,
    pub aodist: f32,
    pub misi: f32,
    pub miststa: f32,
    pub mistdist: f32,
    pub misthi: f32,
    pub mistype: i16,
    /// Background colour (`horr`/`horg`/`horb` in DNA).
    pub color: [f32; 3],
    pub has_node_tree: bool,
    pub lightgroup: String,
    pub probe_resolution: i32,
    pub sun_threshold: f32,
    pub sun_angle: f32,
    pub sun_shadow_maximum_resolution: f32,
    pub sun_shadow_filter_radius: f32,
    pub sun_shadow_jitter_overblur: f32,
    /// Set when an update callback tagged the data-block for the depsgraph.
    pub deg_tagged: bool,
    pub notifiers: Vec<WorldNotifier>,
}

impl Default for World {
    fn default() -> Self {
        Self {
            name: String::new(),
            mode: 0,
            flag: 0,
            aoenergy: 0.0,
            aodist: 0.0,
            misi: 0.0,
            miststa: 0.0,
            mistdist: 0.0,
            misthi: 0.0,
            mistype: 0,
            // The registered default for the `color` property.
            color: [0.05, 0.05, 0.05],
            has_node_tree: false,
            lightgroup: String::new(),
            probe_resolution: 7,
            sun_threshold: 0.0,
            sun_angle: 0.0,
            sun_shadow_maximum_resolution: 0.0,
            sun_shadow_filter_radius: 0.0,
            sun_shadow_jitter_overblur: 0.0,
            deg_tagged: false,
            notifiers: Vec::new(),
        }
    }
}

impl World {
    /// `rna_World_update`: tag for depsgraph, raise the world notifier.
    pub fn update(&mut self) {
        self.deg_tagged = true;
        self.notifiers.push(WorldNotifier::World);
    }

    /// `rna_World_draw_update`: as `update`, plus draw notifiers for the
    /// world and for objects.
    pub fn draw_update(&mut self) {
        self.deg_tagged = true;
        self.notifiers.push(WorldNotifier::WorldDraw);
        self.notifiers.push(WorldNotifier::ObjectDraw);
    }

    // -- WorldLighting (nested view over the same data) --------------------
    pub fn ao_factor(&self) -> f32 {
        self.aoenergy
    }
    pub fn set_ao_factor(&mut self, value: f32) {
        let def = find_property("WorldLighting", "ao_factor").expect("ao_factor def");
        self.aoenergy = def.clamp_to_range(value as f64) as f32;
        self.update();
    }
    pub fn ao_distance(&self) -> f32 {
        self.aodist
    }
    pub fn set_ao_distance(&mut self, value: f32) {
        self.aodist = value.max(0.0);
        self.update();
    }

    // -- WorldMistSettings (nested view over the same data) ----------------
    pub fn use_mist(&self) -> bool {
        self.mode & WO_MIST != 0
    }
    pub fn set_use_mist(&mut self, value: bool) {
        let mut mode = self.mode as i32;
        set_flag_from_test(&mut mode, value, WO_MIST as i32);
        self.mode = mode as i16;
        self.draw_update();
    }
    pub fn mist_intensity(&self) -> f32 {
        self.misi
    }
    pub fn set_mist_intensity(&mut self, value: f32) {
        self.misi = value.clamp(0.0, 1.0);
        self.draw_update();
    }
    pub fn mist_start(&self) -> f32 {
        self.miststa
    }
    pub fn set_mist_start(&mut self, value: f32) {
        self.miststa = value.max(0.0);
        self.draw_update();
    }
    pub fn mist_depth(&self) -> f32 {
        self.mistdist
    }
    pub fn set_mist_depth(&mut self, value: f32) {
        self.mistdist = value.max(0.0);
        self.draw_update();
    }
    pub fn mist_height(&self) -> f32 {
        self.misthi
    }
    pub fn set_mist_height(&mut self, value: f32) {
        self.misthi = value.clamp(0.0, 100.0);
        self.update();
    }
    /// Mist falloff as the enum identifier (`QUADRATIC`, `LINEAR`, ...).
    pub fn mist_falloff(&self) -> Option<&'static str> {
        enum_item_by_value(ENUM_FALLOFF_ITEMS, self.mistype as i64).map(|item| item.identifier)
    }
    pub fn set_mist_falloff(&mut self, identifier: &str) -> bool {
        match enum_item_by_identifier(ENUM_FALLOFF_ITEMS, identifier)
            .and_then(|item| item.value)
        {
            Some(value) => {
                self.mistype = value as i16;
                self.draw_update();
                true
            }
            None => false,
        }
    }

    // -- World -------------------------------------------------------------
    fn flag(&self, bit: i16) -> bool {
        self.flag & bit != 0
    }
    fn set_flag(&mut self, bit: i16, value: bool) {
        let mut flag = self.flag as i32;
        set_flag_from_test(&mut flag, value, bit as i32);
        self.flag = flag as i16;
    }
    pub fn use_eevee_finite_volume(&self) -> bool {
        self.flag(WO_USE_EEVEE_FINITE_VOLUME)
    }
    pub fn set_use_eevee_finite_volume(&mut self, value: bool) {
        // No update callback is registered for this property.
        self.set_flag(WO_USE_EEVEE_FINITE_VOLUME, value);
    }
    pub fn set_color(&mut self, color: [f32; 3]) {
        self.color = color;
        self.draw_update();
    }
    /// The nested lighting/mist pointers are never null: they are views
    /// over this same data-block, so the getters always succeed.
    pub fn light_settings(&self) -> &Self {
        self
    }
    pub fn mist_settings(&self) -> &Self {
        self
    }
    /// Deprecated `use_nodes`: worlds always use nodes, so the getter is
    /// unconditionally true and the setter does nothing.
    pub fn use_nodes(&self) -> bool {
        true
    }
    pub fn set_use_nodes(&mut self, _value: bool) {}
    pub fn lightgroup(&self) -> &str {
        &self.lightgroup
    }
    pub fn lightgroup_length(&self) -> usize {
        self.lightgroup.len()
    }
    pub fn set_lightgroup(&mut self, value: &str) {
        self.lightgroup = value.to_string();
        self.draw_update();
    }
    pub fn probe_resolution(&self) -> Option<&'static str> {
        enum_item_by_value(ENUM_WORLD_PROBE_RESOLUTION_ITEMS, self.probe_resolution as i64)
            .map(|item| item.identifier)
    }
    pub fn set_probe_resolution(&mut self, identifier: &str) -> bool {
        match enum_item_by_identifier(ENUM_WORLD_PROBE_RESOLUTION_ITEMS, identifier)
            .and_then(|item| item.value)
        {
            Some(value) => {
                self.probe_resolution = value as i32;
                self.draw_update();
                true
            }
            None => false,
        }
    }
    pub fn set_sun_threshold(&mut self, value: f32) {
        self.sun_threshold = value.max(0.0);
        self.draw_update();
    }
    pub fn set_sun_angle(&mut self, value: f32) {
        let def = find_property("World", "sun_angle").expect("sun_angle def");
        self.sun_angle = def.clamp_to_range(value as f64) as f32;
        self.draw_update();
    }
    pub fn use_sun_shadow(&self) -> bool {
        self.flag(WO_USE_SUN_SHADOW)
    }
    pub fn set_use_sun_shadow(&mut self, value: bool) {
        self.set_flag(WO_USE_SUN_SHADOW, value);
        self.draw_update();
    }
    pub fn set_sun_shadow_maximum_resolution(&mut self, value: f32) {
        self.sun_shadow_maximum_resolution = value.max(0.0);
        self.draw_update();
    }
    pub fn set_sun_shadow_filter_radius(&mut self, value: f32) {
        self.sun_shadow_filter_radius = value.max(0.0);
        self.draw_update();
    }
    pub fn use_sun_shadow_jitter(&self) -> bool {
        self.flag(WO_USE_SUN_SHADOW_JITTER)
    }
    pub fn set_use_sun_shadow_jitter(&mut self, value: bool) {
        self.set_flag(WO_USE_SUN_SHADOW_JITTER, value);
        self.draw_update();
    }
    pub fn set_sun_shadow_jitter_overblur(&mut self, value: f32) {
        self.sun_shadow_jitter_overblur = value.clamp(0.0, 100.0);
        self.draw_update();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_cover_three_structs() {
        assert_eq!(STRUCT_DEFS.len(), 3);
        assert_eq!(properties_of("World").count(), 15);
        assert_eq!(properties_of("WorldLighting").count(), 2);
        assert_eq!(properties_of("WorldMistSettings").count(), 6);
        let color = find_property("World", "color").unwrap();
        assert_eq!(color.kind, "float_array");
        assert_eq!(color.default_value, Some("default_world_color"));
        let use_nodes = find_property("World", "use_nodes").unwrap();
        assert!(use_nodes.flags.iter().any(|f| f.starts_with("deprecated(")));
    }

    #[test]
    fn enum_values_match_dna() {
        assert_eq!(enum_item_by_identifier(ENUM_FALLOFF_ITEMS, "QUADRATIC").unwrap().value, Some(0));
        assert_eq!(enum_item_by_identifier(ENUM_FALLOFF_ITEMS, "INVERSE_QUADRATIC").unwrap().value, Some(2));
        assert_eq!(enum_item_by_identifier(ENUM_WORLD_PROBE_RESOLUTION_ITEMS, "128").unwrap().value, Some(7));
        assert_eq!(enum_item_by_identifier(ENUM_WORLD_PROBE_RESOLUTION_ITEMS, "4096").unwrap().value, Some(12));
    }

    #[test]
    fn mist_and_flag_accessors_raise_notifiers() {
        let mut world = World::default();
        assert_eq!(world.color, [0.05, 0.05, 0.05]);
        world.set_use_mist(true);
        assert!(world.use_mist());
        assert_eq!(world.notifiers, vec![WorldNotifier::WorldDraw, WorldNotifier::ObjectDraw]);
        assert!(world.set_mist_falloff("LINEAR"));
        assert_eq!(world.mist_falloff(), Some("LINEAR"));
        assert!(!world.set_mist_falloff("NOPE"));
        world.set_use_sun_shadow(true);
        assert!(world.use_sun_shadow());
        assert!(world.deg_tagged);
    }

    #[test]
    fn use_nodes_is_deprecated_constant() {
        let mut world = World::default();
        world.set_use_nodes(false);
        assert!(world.use_nodes());
    }

    #[test]
    fn ranges_clamp() {
        let mut world = World::default();
        world.set_mist_intensity(2.0);
        assert_eq!(world.mist_intensity(), 1.0);
        world.set_sun_angle(10.0);
        assert!((world.sun_angle - std::f32::consts::PI).abs() < 1e-6);
    }
}
