//! Fluid domain, flow and effector RNA definitions, ported from
//! `source/blender/makesrna/intern/rna_fluid.cc` (upstream commit 7d892b4e).
//!
//! The registration tables below carry the struct/property/function/enum
//! definitions of the original file: identifiers, labels, descriptions,
//! SDNA backing, ranges, defaults, update callbacks and accessor names,
//! with enum values resolved against the DNA/RNA headers. Scoped enum
//! tables that share a local name upstream are suffixed (`name#2`, ...).
//! The model section implements the accessor, update and collection
//! behaviour of the runtime half over local stand-in DNA structs.
//! Write-only phase: this file is not yet module-wired or compiled.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_fluid.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 3047;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Mantaflow solver, cache file IO and particle-system creation live in BKE (returned as FluidEffect values); depsgraph/notifiers returned as effects; solver grids are owned stand-in buffers; WITH_FLUID/WITH_OPENVDB conditional properties and enum items are flagged in the tables rather than compiled in/out; enum tables defined in other files are referenced by name only";

/// One entry of an RNA enum item table, with the numeric value resolved
/// against the DNA/RNA headers and the original symbolic expression kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i64,
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: i64,
    pub icon_expr: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Preprocessor condition guarding the item upstream, empty if none.
    pub condition: &'static str,
}

/// A named RNA enum item table defined in this file.
#[derive(Debug, Clone, Copy)]
pub struct EnumTable {
    pub name: &'static str,
    pub items: &'static [EnumItem],
}

impl EnumTable {
    pub fn by_identifier(&self, identifier: &str) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.identifier == identifier)
    }
    pub fn by_value(&self, value: i64) -> Option<&'static EnumItem> {
        self.items.iter().find(|item| item.value == value)
    }
    /// Separator rows upstream carry an empty identifier.
    pub fn is_separator(item: &EnumItem) -> bool {
        item.identifier.is_empty()
    }
}

/// RNA struct registration data (name, base, label, SDNA backing).
#[derive(Debug, Clone, Copy)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub flags: &'static [&'static str],
}

/// RNA property registration data. Ranges, defaults, update notifiers and
/// accessor names are kept as the exact upstream expressions so nothing is
/// silently approximated; `range_bounds` evaluates the common bound forms.
#[derive(Debug, Clone, Copy)]
pub struct PropDef {
    pub struct_name: &'static str,
    pub kind: &'static str,
    pub identifier: &'static str,
    /// Extra builder arguments after the identifier (array length, subtype).
    pub extra: &'static [&'static str],
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub range: &'static str,
    pub soft_range: &'static str,
    pub default_value: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    /// Enum item table name (local or external) for enum properties.
    pub items: &'static str,
    pub struct_type: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub flags: &'static [&'static str],
}

impl PropDef {
    pub fn is_editable(&self) -> bool {
        !self.flags.iter().any(|flag| *flag == "editable(false)")
    }
    pub fn range_bounds(&self) -> Option<(f64, f64)> {
        parse_range(self.range)
    }
    pub fn soft_range_bounds(&self) -> Option<(f64, f64)> {
        parse_range(self.soft_range)
    }
    /// Clamp a numeric value into the hard range, when one is declared.
    pub fn clamp(&self, value: f64) -> f64 {
        match self.range_bounds() {
            Some((lo, hi)) => value.clamp(lo, hi),
            None => value,
        }
    }
}

/// One parameter (or return value) of an RNA function.
#[derive(Debug, Clone, Copy)]
pub struct ParamDef {
    pub kind: &'static str,
    pub identifier: &'static str,
    pub extra: &'static [&'static str],
    pub label: &'static str,
    pub description: &'static str,
    pub range: &'static str,
    pub soft_range: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
    pub struct_type: &'static str,
    pub flags: &'static [&'static str],
}

impl ParamDef {
    pub fn is_return(&self) -> bool {
        self.flags.iter().any(|flag| *flag == "function_return")
    }
    pub fn is_output(&self) -> bool {
        self.flags.iter().any(|flag| *flag == "function_output")
    }
    pub fn is_required(&self) -> bool {
        self.flags.iter().any(|flag| *flag == "required")
    }
}

/// RNA function registration data.
#[derive(Debug, Clone, Copy)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub impl_name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [ParamDef],
}

impl FunctionDef {
    pub fn inputs(&self) -> Vec<&'static ParamDef> {
        self.params
            .iter()
            .filter(|param| !param.is_return() && !param.is_output())
            .collect()
    }
    pub fn return_param(&self) -> Option<&'static ParamDef> {
        self.params.iter().find(|param| param.is_return())
    }
}

/// Evaluate a `"min, max"` range expression. Handles plain numbers and the
/// bound constants used in this file; returns `None` for anything else.
pub fn parse_range(range: &str) -> Option<(f64, f64)> {
    let (lo, hi) = range.split_once(',')?;
    Some((parse_bound(lo.trim())?, parse_bound(hi.trim())?))
}

pub fn parse_bound(text: &str) -> Option<f64> {
    let (sign, rest) = match text.strip_prefix('-') {
        Some(rest) => (-1.0, rest.trim()),
        None => (1.0, text),
    };
    let magnitude = match rest {
        "FLT_MAX" => f32::MAX as f64,
        "INT_MAX" => i32::MAX as f64,
        "INT_MIN" => return Some(i32::MIN as f64),
        "FLT_EPSILON" => f32::EPSILON as f64,
        other => other.trim_end_matches(['f', 'F']).parse::<f64>().ok()?,
    };
    Some(sign * magnitude)
}

pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|def| def.name == name)
}

pub fn properties_of(struct_name: &str) -> Vec<&'static PropDef> {
    PROPERTIES
        .iter()
        .filter(|prop| prop.struct_name == struct_name)
        .collect()
}

pub fn property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES
        .iter()
        .find(|prop| prop.struct_name == struct_name && prop.identifier == identifier)
}

pub fn enum_table(name: &str) -> Option<&'static EnumTable> {
    ENUM_TABLES.iter().find(|table| table.name == name)
}

pub fn function_def(struct_name: &str, identifier: &str) -> Option<&'static FunctionDef> {
    FUNCTIONS
        .iter()
        .find(|func| func.struct_name == struct_name && func.identifier == identifier)
}


pub static STRUCTS: &[StructDef] = &[
    StructDef { name: "FluidDomainSettings", base: "", label: "Domain Settings", description: "Fluid domain settings", sdna: "FluidDomainSettings", flags: &["path_func(\"rna_FluidDomainSettings_path\")"] },
    StructDef { name: "FluidFlowSettings", base: "", label: "Flow Settings", description: "Fluid flow settings", sdna: "FluidFlowSettings", flags: &["path_func(\"rna_FluidFlowSettings_path\")"] },
    StructDef { name: "FluidEffectorSettings", base: "", label: "Effector Settings", description: "Smoke collision settings", sdna: "FluidEffectorSettings", flags: &["path_func(\"rna_FluidEffectorSettings_path\")"] },
];

pub static PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "FluidDomainSettings", kind: "pointer", identifier: "effector_weights", extra: &[], label: "Effector Weights", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "EffectorWeights", update: "", funcs: "", flags: &["editable(false)", "overridable_library"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "pointer", identifier: "effector_group", extra: &[], label: "Effector Collection", description: "Limit effectors to this collection", sdna: "sdna:effector_group", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "Collection", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_reset_dependency\"", funcs: "", flags: &["editable"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "pointer", identifier: "fluid_group", extra: &[], label: "Fluid Collection", description: "Limit fluid objects to this collection", sdna: "sdna:fluid_group", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "Collection", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_reset_dependency\"", funcs: "", flags: &["editable"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "pointer", identifier: "force_collection", extra: &[], label: "Force Collection", description: "Limit forces to this collection", sdna: "sdna:force_group", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "Collection", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_reset_dependency\"", funcs: "", flags: &["editable"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "density_grid", extra: &["32"], label: "Density Grid", description: "Smoke density grid", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_FluidModifier_density_grid_get\"", flags: &["condition:#ifdef WITH_FLUID", "editable(false)", "dynamic(\"rna_FluidModifier_grid_get_length\")"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "velocity_grid", extra: &["32"], label: "Velocity Grid", description: "Smoke velocity grid", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_FluidModifier_velocity_grid_get\"", flags: &["condition:#ifdef WITH_FLUID", "editable(false)", "dynamic(\"rna_FluidModifier_velocity_grid_get_length\")"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "flame_grid", extra: &["32"], label: "Flame Grid", description: "Smoke flame grid", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_FluidModifier_flame_grid_get\"", flags: &["condition:#ifdef WITH_FLUID", "editable(false)", "dynamic(\"rna_FluidModifier_grid_get_length\")"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "color_grid", extra: &["32"], label: "Color Grid", description: "Smoke color grid", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_FluidModifier_color_grid_get\"", flags: &["condition:#ifdef WITH_FLUID", "editable(false)", "dynamic(\"rna_FluidModifier_color_grid_get_length\")"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "heat_grid", extra: &["32"], label: "Heat Grid", description: "Smoke heat grid", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_FluidModifier_heat_grid_get\"", flags: &["condition:#ifdef WITH_FLUID", "editable(false)", "dynamic(\"rna_FluidModifier_heat_grid_get_length\")"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "temperature_grid", extra: &["32"], label: "Temperature Grid", description: "Smoke temperature grid, range 0 to 1 represents 0 to 1000K", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_FluidModifier_temperature_grid_get\"", flags: &["condition:#ifdef WITH_FLUID", "editable(false)", "dynamic(\"rna_FluidModifier_grid_get_length\")"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "start_point", extra: &["3", "PROP_XYZ"], label: "p0", description: "Start point", sdna: "sdna:p0", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &["editable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "cell_size", extra: &["3", "PROP_XYZ"], label: "cell_size", description: "Cell Size", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &["editable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int_array", identifier: "domain_resolution", extra: &["3", "PROP_XYZ"], label: "res", description: "Smoke Grid Resolution", sdna: "sdna:res", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &["editable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "additional_res", extra: &[], label: "Additional", description: "Maximum number of additional cells", sdna: "sdna:adapt_res", range: "0, 512", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "adapt_margin", extra: &[], label: "Margin", description: "Margin added around fluid to minimize boundary interference", sdna: "sdna:adapt_margin", range: "2, 24", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "adapt_threshold", extra: &[], label: "Threshold", description: "Minimum amount of fluid grid values (smoke density, fuel and heat) a cell can contain, before it is considered empty", sdna: "", range: "0.0, 1.0", soft_range: "", default_value: "", step: "0.002", precision: "6", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_adaptive_domain", extra: &[], label: "Adaptive Domain", description: "Adapt simulation resolution and size to fluid", sdna: "sdna:flags:FLUID_DOMAIN_USE_ADAPTIVE_DOMAIN", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_domain_data_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "resolution_max", extra: &[], label: "Maximum Resolution", description: "Resolution used for the fluid domain. Value corresponds to the longest domain side (resolution for other domain sides is calculated automatically).", sdna: "sdna:maxres", range: "6, 10000", soft_range: "24, 10000", default_value: "", step: "2", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_domain_data_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_collision_border_front", extra: &[], label: "Front", description: "Enable collisions with front domain border", sdna: "sdna:border_collisions:FLUID_DOMAIN_BORDER_FRONT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_collision_border_back", extra: &[], label: "Back", description: "Enable collisions with back domain border", sdna: "sdna:border_collisions:FLUID_DOMAIN_BORDER_BACK", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_collision_border_right", extra: &[], label: "Right", description: "Enable collisions with right domain border", sdna: "sdna:border_collisions:FLUID_DOMAIN_BORDER_RIGHT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_collision_border_left", extra: &[], label: "Left", description: "Enable collisions with left domain border", sdna: "sdna:border_collisions:FLUID_DOMAIN_BORDER_LEFT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_collision_border_top", extra: &[], label: "Top", description: "Enable collisions with top domain border", sdna: "sdna:border_collisions:FLUID_DOMAIN_BORDER_TOP", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_collision_border_bottom", extra: &[], label: "Bottom", description: "Enable collisions with bottom domain border", sdna: "sdna:border_collisions:FLUID_DOMAIN_BORDER_BOTTOM", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "gravity", extra: &["3", "PROP_ACCELERATION"], label: "Gravity", description: "Gravity in X, Y and Z direction", sdna: "sdna:gravity", range: "-1000.1, 1000.1", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "domain_type", extra: &[], label: "Domain Type", description: "Change domain type of the simulation", sdna: "sdna:type", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "domain_types", struct_type: "", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_flip_parts_update\"", funcs: "nullptr, \"rna_Fluid_domaintype_set\"", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "delete_in_obstacle", extra: &[], label: "Clear In Obstacle", description: "Delete fluid inside obstacles", sdna: "sdna:flags:FLUID_DOMAIN_DELETE_IN_OBSTACLE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "alpha", extra: &[], label: "Buoyancy Density", description: "Buoyant force based on smoke density (higher value results in faster rising smoke)", sdna: "sdna:alpha", range: "-5.0, 5.0", soft_range: "", default_value: "", step: "0.02", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "beta", extra: &[], label: "Buoyancy Heat", description: "Buoyant force based on smoke heat (higher value results in faster rising smoke)", sdna: "sdna:beta", range: "-5.0, 5.0", soft_range: "", default_value: "", step: "0.02", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "dissolve_speed", extra: &[], label: "Dissolve Speed", description: "Determine how quickly the smoke dissolves (lower value makes smoke disappear faster)", sdna: "sdna:diss_speed", range: "1.0, 10000.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "vorticity", extra: &[], label: "Vorticity", description: "Amount of turbulence and rotation in smoke", sdna: "sdna:vorticity", range: "0.0, 4.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "highres_sampling", extra: &[], label: "Emitter", description: "Method for sampling the high resolution flow", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "smoke_highres_sampling_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_dissolve_smoke", extra: &[], label: "Dissolve Smoke", description: "Let smoke disappear over time", sdna: "sdna:flags:FLUID_DOMAIN_USE_DISSOLVE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_dissolve_smoke_log", extra: &[], label: "Logarithmic Dissolve", description: "Dissolve smoke in a logarithmic fashion. Dissolves quickly at first, but lingers longer.", sdna: "sdna:flags:FLUID_DOMAIN_USE_DISSOLVE_LOG", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "burning_rate", extra: &[], label: "Speed", description: "Speed of the burning reaction (higher value results in smaller flames)", sdna: "", range: "0.01, 4.0", soft_range: "0.01, 2.0", default_value: "", step: "1.0", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "flame_smoke", extra: &[], label: "Smoke", description: "Amount of smoke created by burning fuel", sdna: "", range: "0.0, 8.0", soft_range: "0.0, 4.0", default_value: "", step: "1.0", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "flame_vorticity", extra: &[], label: "Vorticity", description: "Additional vorticity for the flames", sdna: "", range: "0.0, 2.0", soft_range: "0.0, 1.0", default_value: "", step: "1.0", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "flame_ignition", extra: &[], label: "Minimum", description: "Minimum temperature of the flames (higher value results in faster rising flames)", sdna: "", range: "0.5, 5.0", soft_range: "0.5, 2.5", default_value: "", step: "1.0", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "flame_max_temp", extra: &[], label: "Maximum", description: "Maximum temperature of the flames (higher value results in faster rising flames)", sdna: "", range: "1.0, 10.0", soft_range: "1.0, 5.0", default_value: "", step: "1.0", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "flame_smoke_color", extra: &["3", "PROP_COLOR_GAMMA"], label: "Smoke Color", description: "Color of smoke emitted from burning fuel", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "noise_strength", extra: &[], label: "Strength", description: "Strength of noise", sdna: "sdna:noise_strength", range: "0.0, 10.0", soft_range: "", default_value: "", step: "1", precision: "2", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_noisecache_reset\"", funcs: "", flags: &["translation_context(BLT_I18NCONTEXT_AMOUNT)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "noise_pos_scale", extra: &[], label: "Scale", description: "Scale of noise (higher value results in larger vortices)", sdna: "sdna:noise_pos_scale", range: "0.0001, 10.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_noisecache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "noise_time_anim", extra: &[], label: "Time", description: "Animation time of noise", sdna: "sdna:noise_time_anim", range: "0.0001, 10.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_noisecache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "noise_scale", extra: &[], label: "Noise Scale", description: "The noise simulation is scaled up by this factor (compared to the base resolution of the domain)", sdna: "sdna:noise_scale", range: "1, 100", soft_range: "1, 10", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_domain_noise_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_noise", extra: &[], label: "Use Noise", description: "Enable fluid noise (using amplification)", sdna: "sdna:flags:FLUID_DOMAIN_USE_NOISE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "simulation_method", extra: &[], label: "Simulation Method", description: "Change the underlying simulation method", sdna: "sdna:simulation_method", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "simulation_methods", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_domain_data_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "flip_ratio", extra: &[], label: "FLIP Ratio", description: "PIC/FLIP Ratio. A value of 1.0 will result in a completely FLIP based simulation. Use a lower value for simulations which should produce smaller splashes.", sdna: "", range: "0.0, 1.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "particle_randomness", extra: &[], label: "Randomness", description: "Randomness factor for particle sampling", sdna: "", range: "0.0, 10.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "particle_number", extra: &[], label: "Number", description: "Particle number factor (higher value results in more particles)", sdna: "", range: "1, 5", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &["translation_context(BLT_I18NCONTEXT_AMOUNT)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "particle_min", extra: &[], label: "Minimum", description: "Minimum number of particles per cell (ensures that each cell has at least this amount of particles)", sdna: "sdna:particle_minimum", range: "0, 1000", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "particle_max", extra: &[], label: "Maximum", description: "Maximum number of particles per cell (ensures that each cell has at most this amount of particles)", sdna: "sdna:particle_maximum", range: "0, 1000", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "particle_radius", extra: &[], label: "Radius", description: "Particle radius factor. Increase this value if the simulation appears to leak volume, decrease it if the simulation seems to gain volume.", sdna: "", range: "0.0, 10.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "particle_band_width", extra: &[], label: "Width", description: "Particle (narrow) band width (higher value results in thicker band and more particles)", sdna: "", range: "0.0, 1000.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_flip_particles", extra: &[], label: "FLIP", description: "Create liquid particle system", sdna: "sdna:particle_type:FLUID_DOMAIN_PARTICLE_FLIP", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_flip_parts_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_fractions", extra: &[], label: "Fractional Obstacles", description: "Fractional obstacles improve and smoothen the fluid-obstacle boundary", sdna: "sdna:flags:FLUID_DOMAIN_USE_FRACTIONS", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "fractions_threshold", extra: &[], label: "Obstacle Threshold", description: "Determines how much fluid is allowed in an obstacle cell (higher values will tag a boundary cell as an obstacle easier and reduce the boundary smoothening effect)", sdna: "", range: "0.001, 1.0", soft_range: "0.01, 1.0", default_value: "", step: "0.05", precision: "-1", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "fractions_distance", extra: &[], label: "Obstacle Distance", description: "Determines how far apart fluid and obstacle are (higher values will result in fluid being further away from obstacles, smaller values will let fluid move towards the inside of obstacles)", sdna: "", range: "-5.0, 5.0", soft_range: "0.01, 5.0", default_value: "", step: "0.1", precision: "-1", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "sys_particle_maximum", extra: &[], label: "System Maximum", description: "Maximum number of fluid particles that are allowed in this simulation", sdna: "sdna:sys_particle_maximum", range: "0, INT_MAX", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_viscosity", extra: &[], label: "Use Viscosity", description: "Simulate fluids with high viscosity using a special solver", sdna: "sdna:flags:FLUID_DOMAIN_USE_VISCOSITY", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "viscosity_value", extra: &[], label: "Strength", description: "Viscosity of liquid (higher values result in more viscous fluids, a value of 0 will still apply some viscosity)", sdna: "", range: "0.0, 10.0", soft_range: "0.0, 5.0", default_value: "", step: "1.0", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &["translation_context(BLT_I18NCONTEXT_AMOUNT)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_diffusion", extra: &[], label: "Use Diffusion", description: "Enable fluid diffusion settings (e.g. viscosity, surface tension)", sdna: "sdna:flags:FLUID_DOMAIN_USE_DIFFUSION", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "surface_tension", extra: &[], label: "Tension", description: "Surface tension of liquid (higher value results in greater hydrophobic behavior)", sdna: "", range: "0.0, 100.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "viscosity_base", extra: &[], label: "Viscosity Base", description: "Viscosity setting: value that is multiplied by 10 to the power of (exponent*-1)", sdna: "sdna:viscosity_base", range: "0, 10", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "viscosity_exponent", extra: &[], label: "Viscosity Exponent", description: "Negative exponent for the viscosity value (to simplify entering small values e.g. 5*10^-6)", sdna: "sdna:viscosity_exponent", range: "0, 10", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "mesh_concave_upper", extra: &[], label: "Upper Concavity", description: "Upper mesh concavity bound (high values tend to smoothen and fill out concave regions)", sdna: "", range: "0.0, 10.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_meshcache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "mesh_concave_lower", extra: &[], label: "Lower Concavity", description: "Lower mesh concavity bound (high values tend to smoothen and fill out concave regions)", sdna: "", range: "0.0, 10.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_meshcache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "mesh_smoothen_pos", extra: &[], label: "Smoothen Pos", description: "Positive mesh smoothening", sdna: "", range: "0, 100", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_meshcache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "mesh_smoothen_neg", extra: &[], label: "Smoothen Neg", description: "Negative mesh smoothening", sdna: "", range: "0, 100", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_meshcache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "mesh_scale", extra: &[], label: "Mesh scale", description: "The mesh simulation is scaled up by this factor (compared to the base resolution of the domain). For best meshing, it is recommended to adjust the mesh particle radius alongside this value.", sdna: "sdna:mesh_scale", range: "1, 100", soft_range: "1, 10", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_domain_mesh_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "mesh_generator", extra: &[], label: "Mesh generator", description: "Which particle level set generator to use", sdna: "sdna:mesh_generator", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "fluid_mesh_quality_items", struct_type: "", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_mesh", extra: &[], label: "Use Mesh", description: "Enable fluid mesh (using amplification)", sdna: "sdna:flags:FLUID_DOMAIN_USE_MESH", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_speed_vectors", extra: &[], label: "Speed Vectors", description: "Caches velocities of mesh vertices. These will be used (automatically) when rendering with motion blur enabled.", sdna: "sdna:flags:FLUID_DOMAIN_USE_SPEED_VECTORS", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_meshcache_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "mesh_particle_radius", extra: &[], label: "Radius", description: "Particle radius factor (higher value results in larger (meshed) particles). Needs to be adjusted after changing the mesh scale.", sdna: "", range: "0.0, 10.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_meshcache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "sndparticle_potential_min_wavecrest", extra: &[], label: "Minimum Wave Crest Potential", description: "Lower clamping threshold for marking fluid cells as wave crests (lower value results in more marked cells)", sdna: "sdna:sndparticle_tau_min_wc", range: "0.0, 1000.0", soft_range: "", default_value: "", step: "100.0", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "sndparticle_potential_max_wavecrest", extra: &[], label: "Maximum Wave Crest Potential", description: "Upper clamping threshold for marking fluid cells as wave crests (higher value results in less marked cells)", sdna: "sdna:sndparticle_tau_max_wc", range: "0.0, 1000.0", soft_range: "", default_value: "", step: "100.0", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "sndparticle_potential_min_trappedair", extra: &[], label: "Minimum Trapped Air Potential", description: "Lower clamping threshold for marking fluid cells where air is trapped (lower value results in more marked cells)", sdna: "sdna:sndparticle_tau_min_ta", range: "0.0, 1000.0", soft_range: "0.0, 10000.0", default_value: "", step: "100.0", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "sndparticle_potential_max_trappedair", extra: &[], label: "Maximum Trapped Air Potential", description: "Upper clamping threshold for marking fluid cells where air is trapped (higher value results in less marked cells)", sdna: "sdna:sndparticle_tau_max_ta", range: "0.0, 1000.0", soft_range: "", default_value: "", step: "100.0", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "sndparticle_potential_min_energy", extra: &[], label: "Minimum Kinetic Energy Potential", description: "Lower clamping threshold that indicates the fluid speed where cells start to emit particles (lower values result in generally more particles)", sdna: "sdna:sndparticle_tau_min_k", range: "0.0, 1000.0", soft_range: "", default_value: "", step: "100.0", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "sndparticle_potential_max_energy", extra: &[], label: "Maximum Kinetic Energy Potential", description: "Upper clamping threshold that indicates the fluid speed where cells no longer emit more particles (higher value results in generally less particles)", sdna: "sdna:sndparticle_tau_max_k", range: "0.0, 1000.0", soft_range: "", default_value: "", step: "100.0", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "sndparticle_sampling_wavecrest", extra: &[], label: "Wave Crest Sampling", description: "Maximum number of particles generated per wave crest cell per frame", sdna: "sdna:sndparticle_k_wc", range: "0, 10000", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "sndparticle_sampling_trappedair", extra: &[], label: "Trapped Air Sampling", description: "Maximum number of particles generated per trapped air cell per frame", sdna: "sdna:sndparticle_k_ta", range: "0, 10000", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "sndparticle_bubble_buoyancy", extra: &[], label: "Bubble Buoyancy", description: "Amount of buoyancy force that rises bubbles (high value results in bubble movement mainly upwards)", sdna: "sdna:sndparticle_k_b", range: "0.0, 100.0", soft_range: "", default_value: "", step: "", precision: "2", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "sndparticle_bubble_drag", extra: &[], label: "Bubble Drag", description: "Amount of drag force that moves bubbles along with the fluid (high value results in bubble movement mainly along with the fluid)", sdna: "sdna:sndparticle_k_d", range: "0.0, 100.0", soft_range: "", default_value: "", step: "", precision: "2", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "sndparticle_life_min", extra: &[], label: "Minimum Lifetime", description: "Lowest possible particle lifetime", sdna: "sdna:sndparticle_l_min", range: "0.0, 10000.0", soft_range: "", default_value: "", step: "100.0", precision: "1", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "sndparticle_life_max", extra: &[], label: "Maximum Lifetime", description: "Highest possible particle lifetime", sdna: "sdna:sndparticle_l_max", range: "0.0, 10000.0", soft_range: "", default_value: "", step: "100.0", precision: "1", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "sndparticle_boundary", extra: &[], label: "Particles in Boundary", description: "How particles that left the domain are treated", sdna: "sdna:sndparticle_boundary", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "sndparticle_boundary_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "sndparticle_combined_export", extra: &[], label: "Combined Export", description: "Determines which particle systems are created from secondary particles", sdna: "sdna:sndparticle_combined_export", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "sndparticle_combined_export_items", struct_type: "", update: "\"rna_Fluid_combined_export_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "sndparticle_potential_radius", extra: &[], label: "Potential Radius", description: "Radius to compute potential for each cell (higher values are slower but create smoother potential grids)", sdna: "sdna:sndparticle_potential_radius", range: "1, 4", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "sndparticle_update_radius", extra: &[], label: "Update Radius", description: "Radius to compute position update for each particle (higher values are slower but particles move less chaotic)", sdna: "sdna:sndparticle_update_radius", range: "1, 4", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "particle_scale", extra: &[], label: "Particle scale", description: "The particle simulation is scaled up by this factor (compared to the base resolution of the domain)", sdna: "sdna:particle_scale", range: "1, 100", soft_range: "1, 10", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_domain_particles_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_spray_particles", extra: &[], label: "Spray", description: "Create spray particle system", sdna: "sdna:particle_type:FLUID_DOMAIN_PARTICLE_SPRAY", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_spray_parts_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_bubble_particles", extra: &[], label: "Bubble", description: "Create bubble particle system", sdna: "sdna:particle_type:FLUID_DOMAIN_PARTICLE_BUBBLE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_bubble_parts_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_foam_particles", extra: &[], label: "Foam", description: "Create foam particle system", sdna: "sdna:particle_type:FLUID_DOMAIN_PARTICLE_FOAM", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_foam_parts_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_tracer_particles", extra: &[], label: "Tracer", description: "Create tracer particle system", sdna: "sdna:particle_type:FLUID_DOMAIN_PARTICLE_TRACER", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_tracer_parts_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "guide_alpha", extra: &[], label: "Weight", description: "Guiding weight (higher value results in greater lag)", sdna: "sdna:guide_alpha", range: "1.0, 100.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "guide_beta", extra: &[], label: "Size", description: "Guiding size (higher value results in larger vortices)", sdna: "sdna:guide_beta", range: "1, 50", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "guide_vel_factor", extra: &[], label: "Velocity Factor", description: "Guiding velocity factor (higher value results in greater guiding velocities)", sdna: "sdna:guide_vel_factor", range: "0.0, 100.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "guide_source", extra: &[], label: "Guiding source", description: "Choose where to get guiding velocities from", sdna: "sdna:guide_source", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "fluid_guide_source_items", struct_type: "", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "pointer", identifier: "guide_parent", extra: &[], label: "", description: "Use velocities from this object for the guiding effect (object needs to have fluid modifier and be of type domain))", sdna: "sdna:guide_parent", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "Object", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_guidingcache_reset\"", funcs: "nullptr, \"rna_Fluid_guide_parent_set\"", flags: &["editable"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_guide", extra: &[], label: "Use Guiding", description: "Enable fluid guiding", sdna: "sdna:flags:FLUID_DOMAIN_USE_GUIDE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_update\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "cache_frame_start", extra: &["PROP_TIME"], label: "Start", description: "Frame on which the simulation starts (first frame baked)", sdna: "sdna:cache_frame_start", range: "-MAXFRAME, MAXFRAME", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "nullptr, \"rna_Fluid_cache_startframe_set\"", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "cache_frame_end", extra: &["PROP_TIME"], label: "End", description: "Frame on which the simulation stops (last frame baked)", sdna: "sdna:cache_frame_end", range: "-MAXFRAME, MAXFRAME", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "nullptr, \"rna_Fluid_cache_endframe_set\"", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "cache_frame_offset", extra: &["PROP_TIME"], label: "Offset", description: "Frame offset that is used when loading the simulation from the cache. It is not considered when baking the simulation, only when loading it.", sdna: "sdna:cache_frame_offset", range: "-MAXFRAME, MAXFRAME", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "cache_frame_pause_data", extra: &["PROP_TIME"], label: "", description: "", sdna: "sdna:cache_frame_pause_data", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "cache_frame_pause_noise", extra: &["PROP_TIME"], label: "", description: "", sdna: "sdna:cache_frame_pause_noise", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "cache_frame_pause_mesh", extra: &["PROP_TIME"], label: "", description: "", sdna: "sdna:cache_frame_pause_mesh", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "cache_frame_pause_particles", extra: &["PROP_TIME"], label: "", description: "", sdna: "sdna:cache_frame_pause_particles", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "cache_frame_pause_guide", extra: &["PROP_TIME"], label: "", description: "", sdna: "sdna:cache_frame_pause_guide", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "cache_mesh_format", extra: &[], label: "File Format", description: "Select the file format to be used for caching surface data", sdna: "sdna:cache_mesh_format", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "cache_file_type_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_meshcache_reset\"", funcs: "nullptr, \"rna_Fluid_cachetype_mesh_set\", \"rna_Fluid_cachetype_mesh_itemf\"", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "cache_data_format", extra: &[], label: "File Format", description: "Select the file format to be used for caching volumetric data", sdna: "sdna:cache_data_format", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "cache_file_type_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "nullptr, \"rna_Fluid_cachetype_data_set\", \"rna_Fluid_cachetype_volume_itemf\"", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "cache_particle_format", extra: &[], label: "File Format", description: "Select the file format to be used for caching particle data", sdna: "sdna:cache_particle_format", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "cache_file_type_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_particlescache_reset\"", funcs: "nullptr, \"rna_Fluid_cachetype_particle_set\", \"rna_Fluid_cachetype_particle_itemf\"", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "cache_noise_format", extra: &[], label: "File Format", description: "Select the file format to be used for caching noise data", sdna: "sdna:cache_noise_format", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "cache_file_type_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_noisecache_reset\"", funcs: "nullptr, \"rna_Fluid_cachetype_noise_set\", \"rna_Fluid_cachetype_volume_itemf\"", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "cache_type", extra: &[], label: "Type", description: "Change the cache type of the simulation", sdna: "sdna:cache_type", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "cache_types", struct_type: "", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_domain_data_reset\"", funcs: "nullptr, \"rna_Fluid_cachetype_set\"", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "cache_resumable", extra: &[], label: "Resumable", description: "Additional data will be saved so that the bake jobs can be resumed after pausing. Because more data will be written to disk it is recommended to avoid enabling this option when baking at high resolutions.", sdna: "sdna:flags:FLUID_DOMAIN_USE_RESUMABLE_CACHE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "string", identifier: "cache_directory", extra: &["PROP_DIRPATH"], label: "Cache directory", description: "Directory that contains fluid cache files", sdna: "sdna:cache_directory", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_update\"", funcs: "nullptr, nullptr, \"rna_Fluid_cache_directory_set\"", flags: &["maxlength(FILE_MAX)", "path_supports_blend_relative"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "is_cache_baking_data", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKING_DATA", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "has_cache_baked_data", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKED_DATA", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "is_cache_baking_noise", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKING_NOISE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "has_cache_baked_noise", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKED_NOISE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "is_cache_baking_mesh", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKING_MESH", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "has_cache_baked_mesh", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKED_MESH", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "is_cache_baking_particles", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKING_PARTICLES", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "has_cache_baked_particles", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKED_PARTICLES", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "is_cache_baking_guide", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKING_GUIDE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "has_cache_baked_guide", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKED_GUIDE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "is_cache_baking_any", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKING_ALL", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &["editable"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "has_cache_baked_any", extra: &[], label: "", description: "", sdna: "sdna:cache_flag:FLUID_DOMAIN_BAKED_ALL", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &["editable"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "export_manta_script", extra: &[], label: "Export Mantaflow Script", description: "Generate and export Mantaflow script from current domain settings during bake. This is only needed if you plan to analyze the cache (e.g. view grids, velocity vectors, particles) in Mantaflow directly (outside of Blender) after baking the simulation.", sdna: "sdna:flags:FLUID_DOMAIN_EXPORT_MANTA_SCRIPT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_domain_data_reset\"", funcs: "", flags: &["animatable(false)"] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "openvdb_cache_compress_type", extra: &[], label: "Compression", description: "Compression method to be used", sdna: "sdna:openvdb_compression", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_compression_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_domain_data_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "openvdb_data_depth", extra: &[], label: "Data Depth", description: "Bit depth for fluid particles and grids (lower bit values reduce file size)", sdna: "sdna:openvdb_data_depth", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "fluid_data_depth_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_domain_data_reset\"", funcs: "nullptr, nullptr, \"rna_Fluid_data_depth_itemf\"", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "time_scale", extra: &[], label: "Time Scale", description: "Adjust simulation speed", sdna: "sdna:time_scale", range: "0.0001, 10.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_adaptive_timesteps", extra: &[], label: "Adaptive Time Steps", description: "Automatically decide when to perform multiple simulation steps per frame", sdna: "sdna:flags:FLUID_DOMAIN_USE_ADAPTIVE_TIME", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "cfl_condition", extra: &[], label: "CFL", description: "Maximal velocity per cell (greater CFL numbers will minimize the number of simulation steps and the computation time.)", sdna: "sdna:cfl_condition", range: "0.0, 10.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "timesteps_min", extra: &[], label: "Minimum", description: "Minimum number of simulation steps to perform for one frame", sdna: "sdna:timesteps_minimum", range: "1, 100", soft_range: "0, 100", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "int", identifier: "timesteps_max", extra: &[], label: "Maximum", description: "Maximum number of simulation steps to perform for one frame", sdna: "sdna:timesteps_maximum", range: "1, 100", soft_range: "0, 100", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_datacache_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_slice", extra: &[], label: "Slice", description: "Perform a single slice of the domain object", sdna: "sdna:axis_slice_method:AXIS_SLICE_SINGLE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "slice_axis", extra: &[], label: "Axis", description: "", sdna: "sdna:slice_axis", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "axis_slice_position_items", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "slice_per_voxel", extra: &[], label: "Slice Per Voxel", description: "How many slices per voxel should be generated", sdna: "sdna:slice_per_voxel", range: "0.0, 100.0", soft_range: "0.0, 5.0", default_value: "", step: "0.1", precision: "1", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "slice_depth", extra: &["PROP_FACTOR"], label: "Position", description: "Position of the slice", sdna: "sdna:slice_depth", range: "0.0, 1.0", soft_range: "", default_value: "", step: "0.1", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "display_thickness", extra: &[], label: "Thickness", description: "Thickness of smoke display in the viewport", sdna: "sdna:display_thickness", range: "0.001, 1000.0", soft_range: "0.1, 100.0", default_value: "", step: "0.1", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "display_interpolation", extra: &[], label: "Interpolation", description: "Interpolation method to use for smoke/fire volumes in solid mode", sdna: "sdna:interp_method", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "interp_method_item", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "show_gridlines", extra: &[], label: "Gridlines", description: "Show gridlines", sdna: "sdna:show_gridlines", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "show_velocity", extra: &[], label: "Vector Display", description: "Visualize vector fields", sdna: "sdna:draw_velocity", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "vector_display_type", extra: &[], label: "Display Type", description: "", sdna: "sdna:vector_draw_type", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "vector_draw_items", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "vector_field", extra: &[], label: "Field", description: "Vector field to be represented by the display vectors", sdna: "sdna:vector_field", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "vector_field_items", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "vector_scale_with_magnitude", extra: &[], label: "Magnitude", description: "Scale vectors with their magnitudes", sdna: "sdna:vector_scale_with_magnitude", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "vector_show_mac_x", extra: &[], label: "X", description: "Show X-component of MAC Grid", sdna: "sdna:vector_draw_mac_components:VECTOR_DRAW_MAC_X", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "vector_show_mac_y", extra: &[], label: "Y", description: "Show Y-component of MAC Grid", sdna: "sdna:vector_draw_mac_components:VECTOR_DRAW_MAC_Y", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "vector_show_mac_z", extra: &[], label: "Z", description: "Show Z-component of MAC Grid", sdna: "sdna:vector_draw_mac_components:VECTOR_DRAW_MAC_Z", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "vector_scale", extra: &[], label: "Scale", description: "Multiplier for scaling the vectors", sdna: "sdna:vector_scale", range: "0.0, 1000.0", soft_range: "0.0, 100.0", default_value: "", step: "0.1", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "bool", identifier: "use_color_ramp", extra: &[], label: "Grid Display", description: "Render a simulation field while mapping its voxels values to the colors of a ramp or using a predefined color code", sdna: "sdna:use_coba", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "nullptr, \"rna_Fluid_use_color_ramp_set\"", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "color_ramp_field", extra: &[], label: "Field", description: "Simulation field to color map", sdna: "sdna:coba_field", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "coba_field_items", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "nullptr, nullptr, \"rna_Fluid_cobafield_itemf\"", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "color_ramp_field_scale", extra: &[], label: "Scale", description: "Multiplier for scaling the selected field to color map", sdna: "sdna:grid_scale", range: "0.001, 100000.0", soft_range: "0.001, 1000.0", default_value: "", step: "0.1", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "pointer", identifier: "color_ramp", extra: &[], label: "Color Ramp", description: "", sdna: "sdna:coba", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "ColorRamp", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "clipping", extra: &[], label: "Clipping", description: "Value under which voxels are considered empty space to optimize rendering", sdna: "sdna:clipping", range: "0.0, 1.0", soft_range: "", default_value: "", step: "0.1", precision: "6", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "gridlines_color_field", extra: &[], label: "Color Gridlines", description: "Simulation field to color map onto gridlines", sdna: "sdna:gridlines_color_field", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "gridlines_color_field_items", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "gridlines_lower_bound", extra: &[], label: "Lower Bound", description: "Lower bound of the highlighting range", sdna: "sdna:gridlines_lower_bound", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", step: "0.1", precision: "6", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "gridlines_upper_bound", extra: &[], label: "Upper Bound", description: "Upper bound of the highlighting range", sdna: "sdna:gridlines_upper_bound", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", step: "0.1", precision: "6", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float_array", identifier: "gridlines_range_color", extra: &["4", "PROP_COLOR_GAMMA"], label: "Color", description: "Color used to highlight the range", sdna: "sdna:gridlines_range_color", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "enum", identifier: "gridlines_cell_filter", extra: &[], label: "Cell Type", description: "Cell type to be highlighted", sdna: "sdna:gridlines_cell_filter", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "gridlines_cell_filter_items", struct_type: "", update: "NC_OBJECT | ND_DRAW", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidDomainSettings", kind: "float", identifier: "velocity_scale", extra: &[], label: "Velocity Scale", description: "Factor to control the amount of motion blur", sdna: "sdna:velocity_scale", range: "0.0f, FLT_MAX", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "density", extra: &["PROP_FACTOR"], label: "Density", description: "", sdna: "sdna:density", range: "0.0, 10", soft_range: "0.0, 1.0", default_value: "", step: "1.0", precision: "4", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float_array", identifier: "smoke_color", extra: &["3", "PROP_COLOR_GAMMA"], label: "Smoke Color", description: "Color of smoke", sdna: "sdna:color", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "fuel_amount", extra: &[], label: "Flame Rate", description: "", sdna: "", range: "0.0, 10", soft_range: "0.0, 5.0", default_value: "", step: "1.0", precision: "4", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "temperature", extra: &[], label: "Temperature Difference", description: "Temperature difference to ambient temperature", sdna: "sdna:temperature", range: "-10, 10", soft_range: "", default_value: "", step: "1", precision: "1", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "pointer", identifier: "particle_system", extra: &[], label: "Particle Systems", description: "Particle systems emitted from the object", sdna: "sdna:psys", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "ParticleSystem", update: "\"rna_Fluid_reset_dependency\"", funcs: "", flags: &["editable"] },
    PropDef { struct_name: "FluidFlowSettings", kind: "enum", identifier: "flow_type", extra: &[], label: "Flow Type", description: "Change type of fluid in the simulation", sdna: "sdna:type", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "flow_type_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "nullptr, \"rna_Fluid_flowtype_set\"", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "enum", identifier: "flow_behavior", extra: &[], label: "Flow Behavior", description: "Change flow behavior in the simulation", sdna: "sdna:behavior", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "flow_behavior_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "enum", identifier: "flow_source", extra: &[], label: "Source", description: "Change how fluid is emitted", sdna: "sdna:source", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "flow_sources", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "nullptr, \"rna_Fluid_flowsource_set\", \"rna_Fluid_flowsource_itemf\"", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "bool", identifier: "use_absolute", extra: &[], label: "Absolute Density", description: "Only allow given density value in emitter area and will not add up", sdna: "sdna:flags:FLUID_FLOW_ABSOLUTE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "bool", identifier: "use_initial_velocity", extra: &[], label: "Initial Velocity", description: "Fluid has some initial velocity when it is emitted", sdna: "sdna:flags:FLUID_FLOW_INITVELOCITY", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "velocity_factor", extra: &[], label: "Source", description: "Multiplier of source velocity passed to fluid (source velocity is non-zero only if object is moving)", sdna: "sdna:vel_multi", range: "-100.0, 100.0", soft_range: "-2.0, 2.0", default_value: "", step: "0.05", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "velocity_normal", extra: &[], label: "Normal", description: "Amount of normal directional velocity", sdna: "sdna:vel_normal", range: "-100.0, 100.0", soft_range: "-2.0, 2.0", default_value: "", step: "0.05", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "velocity_random", extra: &[], label: "Random", description: "Amount of random velocity", sdna: "sdna:vel_random", range: "0.0, 10.0", soft_range: "0.0, 2.0", default_value: "", step: "0.05", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float_array", identifier: "velocity_coord", extra: &["3", "PROP_VELOCITY"], label: "Initial", description: "Additional initial velocity in X, Y and Z direction (added to source velocity)", sdna: "sdna:vel_coord", range: "-1000.1, 1000.1", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "volume_density", extra: &[], label: "Volume Emission", description: "Controls fluid emission from within the mesh (higher value results in greater emissions from inside the mesh)", sdna: "", range: "0.0, 1.0", soft_range: "", default_value: "", step: "0.05", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "surface_distance", extra: &[], label: "Surface Emission", description: "Height (in domain grid units) of fluid emission above the mesh surface. Higher values result in emission further away from the mesh surface. If this value and the emitter size are smaller than the domain grid unit, fluid will not be created", sdna: "", range: "0.0, 10.0", soft_range: "", default_value: "", step: "0.05", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "bool", identifier: "use_plane_init", extra: &[], label: "Is Planar", description: "Treat this object as a planar and unclosed mesh. Fluid will only be emitted from the mesh surface and based on the surface emission value.", sdna: "sdna:flags:FLUID_FLOW_USE_PLANE_INIT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "particle_size", extra: &[], label: "Size", description: "Particle size in simulation cells", sdna: "", range: "0.1, FLT_MAX", soft_range: "0.5, 5.0", default_value: "", step: "0.05", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "bool", identifier: "use_particle_size", extra: &[], label: "Set Size", description: "Set particle size in simulation cells or use nearest cell", sdna: "sdna:flags:FLUID_FLOW_USE_PART_SIZE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "bool", identifier: "use_inflow", extra: &[], label: "Use Flow", description: "Control when to apply fluid flow", sdna: "sdna:flags:FLUID_FLOW_USE_INFLOW", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "int", identifier: "subframes", extra: &[], label: "Subframes", description: "Number of additional samples to take between frames to improve quality of fast moving flows", sdna: "", range: "0, 200", soft_range: "0, 10", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "string", identifier: "density_vertex_group", extra: &[], label: "Vertex Group", description: "Name of vertex group which determines surface emission rate", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "\"rna_FluidFlow_density_vgroup_get\", \"rna_FluidFlow_density_vgroup_length\", \"rna_FluidFlow_density_vgroup_set\"", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "bool", identifier: "use_texture", extra: &[], label: "Use Texture", description: "Use a texture to control emission strength", sdna: "sdna:flags:FLUID_FLOW_TEXTUREEMIT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "enum", identifier: "texture_map_type", extra: &[], label: "Mapping", description: "Texture mapping type", sdna: "sdna:texture_type", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "flow_texture_types", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &["translation_context(BLT_I18NCONTEXT_ID_TEXTURE)"] },
    PropDef { struct_name: "FluidFlowSettings", kind: "string", identifier: "uv_layer", extra: &[], label: "UV Map", description: "UV map name", sdna: "sdna:uvlayer_name", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "nullptr, nullptr, \"rna_FluidFlow_uvlayer_set\"", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "pointer", identifier: "noise_texture", extra: &[], label: "Texture", description: "Texture that controls emission strength", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &["editable"] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "texture_size", extra: &[], label: "Size", description: "Size of texture mapping", sdna: "", range: "0.01, 10.0", soft_range: "0.1, 5.0", default_value: "", step: "0.05", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidFlowSettings", kind: "float", identifier: "texture_offset", extra: &[], label: "Offset", description: "Z-offset of texture mapping", sdna: "", range: "0.0, 200.0", soft_range: "0.0, 100.0", default_value: "", step: "0.05", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_flow_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidEffectorSettings", kind: "enum", identifier: "effector_type", extra: &[], label: "Effector Type", description: "Change type of effector in the simulation", sdna: "sdna:type", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "effector_type_items", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_effector_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidEffectorSettings", kind: "float", identifier: "surface_distance", extra: &[], label: "Surface", description: "Additional distance around mesh surface to consider as effector", sdna: "", range: "0.0, 10.0", soft_range: "", default_value: "", step: "0.05", precision: "5", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_effector_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidEffectorSettings", kind: "bool", identifier: "use_plane_init", extra: &[], label: "Is Planar", description: "Treat this object as a planar, unclosed mesh", sdna: "sdna:flags:FLUID_EFFECTOR_USE_PLANE_INIT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_domain_data_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidEffectorSettings", kind: "float", identifier: "velocity_factor", extra: &[], label: "Source", description: "Multiplier of obstacle velocity", sdna: "sdna:vel_multi", range: "-100.0, 100.0", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_effector_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidEffectorSettings", kind: "enum", identifier: "guide_mode", extra: &[], label: "Guiding mode", description: "How to create guiding velocities", sdna: "sdna:guide_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "fluid_guide_mode_items", struct_type: "", update: "NC_OBJECT | ND_DRAW, \"rna_Fluid_effector_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidEffectorSettings", kind: "bool", identifier: "use_effector", extra: &[], label: "Enabled", description: "Control when to apply the effector", sdna: "sdna:flags:FLUID_EFFECTOR_USE_EFFEC", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_effector_reset\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FluidEffectorSettings", kind: "int", identifier: "subframes", extra: &[], label: "Subframes", description: "Number of additional samples to take between frames to improve quality of fast moving effector objects", sdna: "", range: "0, 200", soft_range: "0, 10", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER, \"rna_Fluid_effector_reset\"", funcs: "", flags: &[] },
];

pub static FUNCTIONS: &[FunctionDef] = &[
];

pub static ENUM_TABLES: &[EnumTable] = &[
    EnumTable { name: "domain_types", items: &[EnumItem { value: 0, value_expr: "FLUID_DOMAIN_TYPE_GAS", identifier: "GAS", icon: 0, icon_expr: "0", name: "Gas", description: "Create domain for gases", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_DOMAIN_TYPE_LIQUID", identifier: "LIQUID", icon: 0, icon_expr: "0", name: "Liquid", description: "Create domain for liquids", condition: "" }] },
    EnumTable { name: "prop_compression_items", items: &[EnumItem { value: 1, value_expr: "VDB_COMPRESSION_ZIP", identifier: "ZIP", icon: 0, icon_expr: "0", name: "Zip", description: "Effective but slow compression", condition: "" }, EnumItem { value: 0, value_expr: "VDB_COMPRESSION_BLOSC", identifier: "BLOSC", icon: 0, icon_expr: "0", name: "Blosc", description: "Multithreaded compression, similar in size and quality as 'Zip'", condition: "#ifdef WITH_OPENVDB_BLOSC" }, EnumItem { value: 2, value_expr: "VDB_COMPRESSION_NONE", identifier: "NONE", icon: 0, icon_expr: "0", name: "None", description: "Do not use any compression", condition: "" }] },
    EnumTable { name: "smoke_highres_sampling_items", items: &[EnumItem { value: 2, value_expr: "SM_HRES_FULLSAMPLE", identifier: "FULLSAMPLE", icon: 0, icon_expr: "0", name: "Full Sample", description: "", condition: "" }, EnumItem { value: 1, value_expr: "SM_HRES_LINEAR", identifier: "LINEAR", icon: 0, icon_expr: "0", name: "Linear", description: "", condition: "" }, EnumItem { value: 0, value_expr: "SM_HRES_NEAREST", identifier: "NEAREST", icon: 0, icon_expr: "0", name: "Nearest", description: "", condition: "" }] },
    EnumTable { name: "cache_types", items: &[EnumItem { value: 0, value_expr: "FLUID_DOMAIN_CACHE_REPLAY", identifier: "REPLAY", icon: 0, icon_expr: "0", name: "Replay", description: "Use the timeline to bake the scene", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_DOMAIN_CACHE_MODULAR", identifier: "MODULAR", icon: 0, icon_expr: "0", name: "Modular", description: "Bake every stage of the simulation separately", condition: "" }, EnumItem { value: 2, value_expr: "FLUID_DOMAIN_CACHE_ALL", identifier: "ALL", icon: 0, icon_expr: "0", name: "All", description: "Bake all simulation settings at once", condition: "" }] },
    EnumTable { name: "fluid_data_depth_items", items: &[EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: 0, icon_expr: "0", name: "", description: "", condition: "" }] },
    EnumTable { name: "fluid_mesh_quality_items", items: &[EnumItem { value: 0, value_expr: "FLUID_DOMAIN_MESH_IMPROVED", identifier: "IMPROVED", icon: 0, icon_expr: "0", name: "Final", description: "Use improved particle level set (slower but more precise and with mesh smoothening options)", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_DOMAIN_MESH_UNION", identifier: "UNION", icon: 0, icon_expr: "0", name: "Preview", description: "Use union particle level set (faster but lower quality)", condition: "" }] },
    EnumTable { name: "fluid_guide_source_items", items: &[EnumItem { value: 0, value_expr: "FLUID_DOMAIN_GUIDE_SRC_DOMAIN", identifier: "DOMAIN", icon: 0, icon_expr: "0", name: "Domain", description: "Use a fluid domain for guiding (domain needs to be baked already so that velocities can be extracted). Guiding domain can be of any type (i.e. gas or liquid).", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_DOMAIN_GUIDE_SRC_EFFECTOR", identifier: "EFFECTOR", icon: 0, icon_expr: "0", name: "Effector", description: "Use guiding (effector) objects to create fluid guiding (guiding objects should be animated and baked once set up completely)", condition: "" }] },
    EnumTable { name: "cache_file_type_items", items: &[EnumItem { value: 1, value_expr: "FLUID_DOMAIN_FILE_UNI", identifier: "UNI", icon: 0, icon_expr: "0", name: "Uni Cache", description: "Uni file format (.uni)", condition: "" }, EnumItem { value: 2, value_expr: "FLUID_DOMAIN_FILE_OPENVDB", identifier: "OPENVDB", icon: 0, icon_expr: "0", name: "OpenVDB", description: "OpenVDB file format (.vdb)", condition: "" }, EnumItem { value: 4, value_expr: "FLUID_DOMAIN_FILE_RAW", identifier: "RAW", icon: 0, icon_expr: "0", name: "Raw Cache", description: "Raw file format (.raw)", condition: "" }] },
    EnumTable { name: "interp_method_item", items: &[EnumItem { value: 0, value_expr: "FLUID_DISPLAY_INTERP_LINEAR", identifier: "LINEAR", icon: 0, icon_expr: "0", name: "Linear", description: "Good smoothness and speed", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_DISPLAY_INTERP_CUBIC", identifier: "CUBIC", icon: 0, icon_expr: "0", name: "Cubic", description: "Smoothed high quality interpolation, but slower", condition: "" }, EnumItem { value: 2, value_expr: "FLUID_DISPLAY_INTERP_CLOSEST", identifier: "CLOSEST", icon: 0, icon_expr: "0", name: "Closest", description: "No interpolation", condition: "" }] },
    EnumTable { name: "axis_slice_position_items", items: &[EnumItem { value: 0, value_expr: "SLICE_AXIS_AUTO", identifier: "AUTO", icon: 0, icon_expr: "0", name: "Auto", description: "Adjust slice direction according to the view direction", condition: "" }, EnumItem { value: 1, value_expr: "SLICE_AXIS_X", identifier: "X", icon: 0, icon_expr: "0", name: "X", description: "Slice along the X axis", condition: "" }, EnumItem { value: 2, value_expr: "SLICE_AXIS_Y", identifier: "Y", icon: 0, icon_expr: "0", name: "Y", description: "Slice along the Y axis", condition: "" }, EnumItem { value: 3, value_expr: "SLICE_AXIS_Z", identifier: "Z", icon: 0, icon_expr: "0", name: "Z", description: "Slice along the Z axis", condition: "" }] },
    EnumTable { name: "vector_draw_items", items: &[EnumItem { value: 0, value_expr: "VECTOR_DRAW_NEEDLE", identifier: "NEEDLE", icon: 0, icon_expr: "0", name: "Needle", description: "Display vectors as needles", condition: "" }, EnumItem { value: 1, value_expr: "VECTOR_DRAW_STREAMLINE", identifier: "STREAMLINE", icon: 0, icon_expr: "0", name: "Streamlines", description: "Display vectors as streamlines", condition: "" }, EnumItem { value: 2, value_expr: "VECTOR_DRAW_MAC", identifier: "MAC", icon: 0, icon_expr: "0", name: "MAC Grid", description: "Display vector field as MAC grid", condition: "" }] },
    EnumTable { name: "vector_field_items", items: &[EnumItem { value: 0, value_expr: "FLUID_DOMAIN_VECTOR_FIELD_VELOCITY", identifier: "FLUID_VELOCITY", icon: 0, icon_expr: "0", name: "Fluid Velocity", description: "Velocity field of the fluid domain", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_DOMAIN_VECTOR_FIELD_GUIDE_VELOCITY", identifier: "GUIDE_VELOCITY", icon: 0, icon_expr: "0", name: "Guide Velocity", description: "Guide velocity field of the fluid domain", condition: "" }, EnumItem { value: 2, value_expr: "FLUID_DOMAIN_VECTOR_FIELD_FORCE", identifier: "FORCE", icon: 0, icon_expr: "0", name: "Force", description: "Force field of the fluid domain", condition: "" }] },
    EnumTable { name: "gridlines_color_field_items", items: &[EnumItem { value: 0, value_expr: "FLUID_GRIDLINE_COLOR_TYPE_NONE", identifier: "NONE", icon: 0, icon_expr: "0", name: "None", description: "None", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_GRIDLINE_COLOR_TYPE_FLAGS", identifier: "FLAGS", icon: 0, icon_expr: "0", name: "Flags", description: "Flag grid of the fluid domain", condition: "" }, EnumItem { value: 2, value_expr: "FLUID_GRIDLINE_COLOR_TYPE_RANGE", identifier: "RANGE", icon: 0, icon_expr: "0", name: "Highlight Range", description: "Highlight the voxels with values of the color mapped field within the range", condition: "" }] },
    EnumTable { name: "gridlines_cell_filter_items", items: &[EnumItem { value: 0, value_expr: "FLUID_CELL_TYPE_NONE", identifier: "NONE", icon: 0, icon_expr: "0", name: "None", description: "Highlight the cells regardless of their type", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_CELL_TYPE_FLUID", identifier: "FLUID", icon: 0, icon_expr: "0", name: "Fluid", description: "Highlight only the cells of type Fluid", condition: "" }, EnumItem { value: 2, value_expr: "FLUID_CELL_TYPE_OBSTACLE", identifier: "OBSTACLE", icon: 0, icon_expr: "0", name: "Obstacle", description: "Highlight only the cells of type Obstacle", condition: "" }, EnumItem { value: 4, value_expr: "FLUID_CELL_TYPE_EMPTY", identifier: "EMPTY", icon: 0, icon_expr: "0", name: "Empty", description: "Highlight only the cells of type Empty", condition: "" }, EnumItem { value: 8, value_expr: "FLUID_CELL_TYPE_INFLOW", identifier: "INFLOW", icon: 0, icon_expr: "0", name: "Inflow", description: "Highlight only the cells of type Inflow", condition: "" }, EnumItem { value: 16, value_expr: "FLUID_CELL_TYPE_OUTFLOW", identifier: "OUTFLOW", icon: 0, icon_expr: "0", name: "Outflow", description: "Highlight only the cells of type Outflow", condition: "" }] },
    EnumTable { name: "sndparticle_boundary_items", items: &[EnumItem { value: 0, value_expr: "SNDPARTICLE_BOUNDARY_DELETE", identifier: "DELETE", icon: 0, icon_expr: "0", name: "Delete", description: "Delete secondary particles that are inside obstacles or left the domain", condition: "" }, EnumItem { value: 1, value_expr: "SNDPARTICLE_BOUNDARY_PUSHOUT", identifier: "PUSHOUT", icon: 0, icon_expr: "0", name: "Push Out", description: "Push secondary particles that left the domain back into the domain", condition: "" }] },
    EnumTable { name: "sndparticle_combined_export_items", items: &[EnumItem { value: 0, value_expr: "SNDPARTICLE_COMBINED_EXPORT_OFF", identifier: "OFF", icon: 0, icon_expr: "0", name: "Off", description: "Create a separate particle system for every secondary particle type", condition: "" }, EnumItem { value: 1, value_expr: "SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM", identifier: "SPRAY_FOAM", icon: 0, icon_expr: "0", name: "Spray + Foam", description: "Spray and foam particles are saved in the same particle system", condition: "" }, EnumItem { value: 2, value_expr: "SNDPARTICLE_COMBINED_EXPORT_SPRAY_BUBBLE", identifier: "SPRAY_BUBBLES", icon: 0, icon_expr: "0", name: "Spray + Bubbles", description: "Spray and bubble particles are saved in the same particle system", condition: "" }, EnumItem { value: 3, value_expr: "SNDPARTICLE_COMBINED_EXPORT_FOAM_BUBBLE", identifier: "FOAM_BUBBLES", icon: 0, icon_expr: "0", name: "Foam + Bubbles", description: "Foam and bubbles particles are saved in the same particle system", condition: "" }, EnumItem { value: 4, value_expr: "SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM_BUBBLE", identifier: "SPRAY_FOAM_BUBBLES", icon: 0, icon_expr: "0", name: "Spray + Foam + Bubbles", description: "Create one particle system that contains all three secondary particle types", condition: "" }] },
    EnumTable { name: "simulation_methods", items: &[EnumItem { value: 1, value_expr: "FLUID_DOMAIN_METHOD_FLIP", identifier: "FLIP", icon: 0, icon_expr: "0", name: "FLIP", description: "Use FLIP as the simulation method (more splashy behavior)", condition: "" }, EnumItem { value: 2, value_expr: "FLUID_DOMAIN_METHOD_APIC", identifier: "APIC", icon: 0, icon_expr: "0", name: "APIC", description: "Use APIC as the simulation method (more energetic and stable behavior)", condition: "" }] },
    EnumTable { name: "coba_field_items", items: &[EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: 0, icon_expr: "0", name: "", description: "", condition: "" }] },
    EnumTable { name: "flow_type_items", items: &[EnumItem { value: 1, value_expr: "FLUID_FLOW_TYPE_SMOKE", identifier: "SMOKE", icon: 0, icon_expr: "0", name: "Smoke", description: "Add smoke", condition: "" }, EnumItem { value: 3, value_expr: "FLUID_FLOW_TYPE_SMOKEFIRE", identifier: "BOTH", icon: 0, icon_expr: "0", name: "Fire + Smoke", description: "Add fire and smoke", condition: "" }, EnumItem { value: 2, value_expr: "FLUID_FLOW_TYPE_FIRE", identifier: "FIRE", icon: 0, icon_expr: "0", name: "Fire", description: "Add fire", condition: "" }, EnumItem { value: 4, value_expr: "FLUID_FLOW_TYPE_LIQUID", identifier: "LIQUID", icon: 0, icon_expr: "0", name: "Liquid", description: "Add liquid", condition: "" }] },
    EnumTable { name: "flow_behavior_items", items: &[EnumItem { value: 0, value_expr: "FLUID_FLOW_BEHAVIOR_INFLOW", identifier: "INFLOW", icon: 0, icon_expr: "0", name: "Inflow", description: "Add fluid to simulation", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_FLOW_BEHAVIOR_OUTFLOW", identifier: "OUTFLOW", icon: 0, icon_expr: "0", name: "Outflow", description: "Delete fluid from simulation", condition: "" }, EnumItem { value: 2, value_expr: "FLUID_FLOW_BEHAVIOR_GEOMETRY", identifier: "GEOMETRY", icon: 0, icon_expr: "0", name: "Geometry", description: "Only use given geometry for fluid", condition: "" }] },
    EnumTable { name: "flow_sources", items: &[EnumItem { value: 0, value_expr: "0", identifier: "NONE", icon: 0, icon_expr: "0", name: "", description: "", condition: "" }] },
    EnumTable { name: "flow_texture_types", items: &[EnumItem { value: 0, value_expr: "FLUID_FLOW_TEXTURE_MAP_AUTO", identifier: "AUTO", icon: 0, icon_expr: "0", name: "Generated", description: "Generated coordinates centered to flow object", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_FLOW_TEXTURE_MAP_UV", identifier: "UV", icon: 0, icon_expr: "0", name: "UV", description: "Use UV layer for texture coordinates", condition: "" }] },
    EnumTable { name: "effector_type_items", items: &[EnumItem { value: 0, value_expr: "FLUID_EFFECTOR_TYPE_COLLISION", identifier: "COLLISION", icon: 0, icon_expr: "0", name: "Collision", description: "Create collision object", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_EFFECTOR_TYPE_GUIDE", identifier: "GUIDE", icon: 0, icon_expr: "0", name: "Guide", description: "Create guide object", condition: "" }] },
    EnumTable { name: "fluid_guide_mode_items", items: &[EnumItem { value: 0, value_expr: "FLUID_EFFECTOR_GUIDE_MAX", identifier: "MAXIMUM", icon: 0, icon_expr: "0", name: "Maximize", description: "Compare velocities from previous frame with new velocities from current frame and keep the maximum", condition: "" }, EnumItem { value: 1, value_expr: "FLUID_EFFECTOR_GUIDE_MIN", identifier: "MINIMUM", icon: 0, icon_expr: "0", name: "Minimize", description: "Compare velocities from previous frame with new velocities from current frame and keep the minimum", condition: "" }, EnumItem { value: 2, value_expr: "FLUID_EFFECTOR_GUIDE_OVERRIDE", identifier: "OVERRIDE", icon: 0, icon_expr: "0", name: "Override", description: "Always write new guide velocities for every frame (each frame only contains current velocities from guiding objects)", condition: "" }, EnumItem { value: 3, value_expr: "FLUID_EFFECTOR_GUIDE_AVERAGED", identifier: "AVERAGED", icon: 0, icon_expr: "0", name: "Averaged", description: "Take average of velocities from previous frame and new velocities from current frame", condition: "" }] },
];


// ---------------------------------------------------------------------------
// Local stand-in model for the fluid settings this file exposes, plus the
// update / cache-reset / particle-system / item-list / grid logic of the
// runtime half. Depsgraph tags and notifiers become returned `FluidEffect`
// values; the Mantaflow solver grids become owned vectors in `GridData`.
// ---------------------------------------------------------------------------

pub const FLUID_DOMAIN_TYPE_GAS: i32 = 0;
pub const FLUID_DOMAIN_TYPE_LIQUID: i32 = 1;
pub const FLUID_DOMAIN_CACHE_REPLAY: i32 = 0;
pub const FLUID_DOMAIN_CACHE_MODULAR: i32 = 1;
pub const FLUID_DOMAIN_CACHE_ALL: i32 = 2;

pub const FLUID_DOMAIN_PARTICLE_FLIP: i32 = 1 << 0;
pub const FLUID_DOMAIN_PARTICLE_SPRAY: i32 = 1 << 1;
pub const FLUID_DOMAIN_PARTICLE_BUBBLE: i32 = 1 << 2;
pub const FLUID_DOMAIN_PARTICLE_FOAM: i32 = 1 << 3;
pub const FLUID_DOMAIN_PARTICLE_TRACER: i32 = 1 << 4;

pub const FLUID_DOMAIN_OUTDATED_DATA: i32 = 1 << 10;
pub const FLUID_DOMAIN_OUTDATED_NOISE: i32 = 1 << 11;
pub const FLUID_DOMAIN_OUTDATED_MESH: i32 = 1 << 12;
pub const FLUID_DOMAIN_OUTDATED_PARTICLES: i32 = 1 << 13;
pub const FLUID_DOMAIN_OUTDATED_GUIDE: i32 = 1 << 14;

pub const FLUID_DOMAIN_FILE_UNI: i32 = 1 << 0;
pub const FLUID_DOMAIN_FILE_OPENVDB: i32 = 1 << 1;
pub const FLUID_DOMAIN_FILE_RAW: i32 = 1 << 2;
pub const FLUID_DOMAIN_FILE_OBJECT: i32 = 1 << 3;
pub const FLUID_DOMAIN_FILE_BIN_OBJECT: i32 = 1 << 4;

pub const SNDPARTICLE_COMBINED_EXPORT_OFF: i32 = 0;
pub const SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM: i32 = 1;
pub const SNDPARTICLE_COMBINED_EXPORT_SPRAY_BUBBLE: i32 = 2;
pub const SNDPARTICLE_COMBINED_EXPORT_FOAM_BUBBLE: i32 = 3;
pub const SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM_BUBBLE: i32 = 4;

pub const PART_FLUID_FLIP: i32 = 4;
pub const PART_FLUID_SPRAY: i32 = 5;
pub const PART_FLUID_BUBBLE: i32 = 6;
pub const PART_FLUID_FOAM: i32 = 7;
pub const PART_FLUID_TRACER: i32 = 8;
pub const PART_FLUID_SPRAYFOAM: i32 = 9;
pub const PART_FLUID_SPRAYBUBBLE: i32 = 10;
pub const PART_FLUID_FOAMBUBBLE: i32 = 11;
pub const PART_FLUID_SPRAYFOAMBUBBLE: i32 = 12;

pub const FLUID_FLOW_TYPE_SMOKE: i32 = 1;
pub const FLUID_FLOW_TYPE_FIRE: i32 = 2;
pub const FLUID_FLOW_TYPE_SMOKEFIRE: i32 = 3;
pub const FLUID_FLOW_TYPE_LIQUID: i32 = 4;
pub const FLUID_FLOW_SOURCE_PARTICLES: i32 = 0;
pub const FLUID_FLOW_SOURCE_MESH: i32 = 1;
pub const FLUID_FLOW_NEEDS_UPDATE: i32 = 1 << 7;
pub const FLUID_EFFECTOR_NEEDS_UPDATE: i32 = 1 << 3;
pub const FLUID_DOMAIN_USE_NOISE: i32 = 1 << 1;

pub const VDB_PRECISION_HALF_FLOAT: i32 = 0;
pub const VDB_PRECISION_FULL_FLOAT: i32 = 1;
pub const VDB_PRECISION_MINI_FLOAT: i32 = 2;

pub const FLUID_DOMAIN_FIELD_DENSITY: i32 = 0;
pub const FLUID_DOMAIN_FIELD_HEAT: i32 = 1;
pub const FLUID_DOMAIN_FIELD_FUEL: i32 = 2;
pub const FLUID_DOMAIN_FIELD_FLAME: i32 = 4;
pub const FLUID_DOMAIN_FIELD_VELOCITY_X: i32 = 5;
pub const FLUID_DOMAIN_FIELD_VELOCITY_Y: i32 = 6;
pub const FLUID_DOMAIN_FIELD_VELOCITY_Z: i32 = 7;
pub const FLUID_DOMAIN_FIELD_COLOR_R: i32 = 8;
pub const FLUID_DOMAIN_FIELD_COLOR_G: i32 = 9;
pub const FLUID_DOMAIN_FIELD_COLOR_B: i32 = 10;
pub const FLUID_DOMAIN_FIELD_FORCE_X: i32 = 11;
pub const FLUID_DOMAIN_FIELD_FORCE_Y: i32 = 12;
pub const FLUID_DOMAIN_FIELD_FORCE_Z: i32 = 13;
pub const FLUID_DOMAIN_FIELD_PHI: i32 = 14;
pub const FLUID_DOMAIN_FIELD_PHI_IN: i32 = 15;
pub const FLUID_DOMAIN_FIELD_PHI_OUT: i32 = 16;
pub const FLUID_DOMAIN_FIELD_PHI_OBSTACLE: i32 = 17;
pub const FLUID_DOMAIN_FIELD_FLAGS: i32 = 18;
pub const FLUID_DOMAIN_FIELD_PRESSURE: i32 = 19;

/// Side effects an update callback would have had upstream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FluidEffect {
    TagGeometry,
    RelationsUpdate,
    Notifier(&'static str),
    /// Free the named cache categories (outdated-flag bitmask).
    CacheFree(i32),
    ModifierReset,
    ParticleSystemCreated { settings_name: String, name: String, type_: i32 },
    ParticleSystemDestroyed { type_: i32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticleSystem {
    pub type_: i32,
    pub name: String,
    pub settings_name: String,
}

/// Owned solver grids standing in for the Mantaflow buffers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GridData {
    pub noise_res: [i32; 3],
    pub density: Vec<f32>,
    pub noise_density: Vec<f32>,
    pub velocity_x: Vec<f32>,
    pub velocity_y: Vec<f32>,
    pub velocity_z: Vec<f32>,
    /// RGBA per cell; empty means "use the fixed active colour".
    pub color_rgba: Vec<f32>,
    pub noise_color_rgba: Vec<f32>,
    pub flame: Vec<f32>,
    pub noise_flame: Vec<f32>,
    pub heat: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FluidDomainSettings {
    pub type_: i32,
    pub flags: i32,
    pub cache_type: i32,
    pub cache_flag: i32,
    pub cache_directory: String,
    pub cache_frame_start: i32,
    pub cache_frame_end: i32,
    pub cache_mesh_format: i32,
    pub cache_data_format: i32,
    pub cache_particle_format: i32,
    pub cache_noise_format: i32,
    pub particle_type: i32,
    pub sndparticle_combined_export: i32,
    pub res: [i32; 3],
    pub guide_parent_name: Option<String>,
    pub guide_res: [i32; 3],
    pub use_coba: bool,
    pub coba_present: bool,
    pub coba_field: i32,
    pub active_color: [f32; 3],
    pub flame_ignition: f32,
    pub flame_max_temp: f32,
    /// Whether the modifier/domain pair exists (cache resets no-op without).
    pub has_domain: bool,
    pub grid: Option<GridData>,
}

impl Default for FluidDomainSettings {
    fn default() -> Self {
        Self {
            type_: FLUID_DOMAIN_TYPE_GAS,
            flags: 0,
            cache_type: FLUID_DOMAIN_CACHE_REPLAY,
            cache_flag: 0,
            cache_directory: String::new(),
            cache_frame_start: 1,
            cache_frame_end: 250,
            cache_mesh_format: FLUID_DOMAIN_FILE_BIN_OBJECT,
            cache_data_format: FLUID_DOMAIN_FILE_UNI,
            cache_particle_format: FLUID_DOMAIN_FILE_UNI,
            cache_noise_format: FLUID_DOMAIN_FILE_UNI,
            particle_type: 0,
            sndparticle_combined_export: SNDPARTICLE_COMBINED_EXPORT_OFF,
            res: [0; 3],
            guide_parent_name: None,
            guide_res: [0; 3],
            use_coba: false,
            coba_present: false,
            coba_field: FLUID_DOMAIN_FIELD_DENSITY,
            active_color: [0.0; 3],
            flame_ignition: 0.0,
            flame_max_temp: 0.0,
            has_domain: false,
            grid: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FluidFlowSettings {
    pub type_: i32,
    pub source: i32,
    pub flags: i32,
    pub surface_distance: f32,
    /// Index into the object's vertex groups, -1 for none.
    pub vgroup_density: i32,
    pub uvlayer_name: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FluidEffectorSettings {
    pub flags: i32,
}

/// Object carrying a fluid modifier: domain settings plus particle systems.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FluidObject {
    pub is_mesh: bool,
    pub domain: FluidDomainSettings,
    pub particle_systems: Vec<ParticleSystem>,
}

fn escape_name(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

/// RNA paths of the three settings structs inside a modifier.
pub fn domain_settings_path(modifier_name: &str) -> String {
    format!("modifiers[\"{}\"].domain_settings", escape_name(modifier_name))
}
pub fn flow_settings_path(modifier_name: &str) -> String {
    format!("modifiers[\"{}\"].flow_settings", escape_name(modifier_name))
}
pub fn effector_settings_path(modifier_name: &str) -> String {
    format!("modifiers[\"{}\"].effector_settings", escape_name(modifier_name))
}

impl FluidObject {
    /// `rna_Fluid_update`.
    pub fn update(&self) -> Vec<FluidEffect> {
        vec![FluidEffect::TagGeometry, FluidEffect::Notifier("NC_OBJECT|ND_DRAW")]
    }

    /// `rna_Fluid_dependency_update`.
    pub fn dependency_update(&self) -> Vec<FluidEffect> {
        let mut effects = self.update();
        effects.push(FluidEffect::RelationsUpdate);
        effects
    }

    fn cache_reset(&self, mut cache_map: i32, guide_in_replay: bool) -> Vec<FluidEffect> {
        let mut effects = Vec::new();
        if self.domain.has_domain {
            if guide_in_replay && self.domain.cache_type == FLUID_DOMAIN_CACHE_REPLAY {
                cache_map |= FLUID_DOMAIN_OUTDATED_GUIDE;
            }
            effects.push(FluidEffect::CacheFree(cache_map));
        }
        effects.push(FluidEffect::TagGeometry);
        effects
    }

    /// Data cache reset also invalidates noise/mesh/particles (and the
    /// guiding cache in replay mode).
    pub fn datacache_reset(&self) -> Vec<FluidEffect> {
        self.cache_reset(
            FLUID_DOMAIN_OUTDATED_DATA
                | FLUID_DOMAIN_OUTDATED_NOISE
                | FLUID_DOMAIN_OUTDATED_MESH
                | FLUID_DOMAIN_OUTDATED_PARTICLES,
            true,
        )
    }
    pub fn noisecache_reset(&self) -> Vec<FluidEffect> {
        self.cache_reset(FLUID_DOMAIN_OUTDATED_NOISE, false)
    }
    pub fn meshcache_reset(&self) -> Vec<FluidEffect> {
        self.cache_reset(FLUID_DOMAIN_OUTDATED_MESH, false)
    }
    pub fn particlescache_reset(&self) -> Vec<FluidEffect> {
        self.cache_reset(FLUID_DOMAIN_OUTDATED_PARTICLES, false)
    }
    pub fn guidingcache_reset(&self) -> Vec<FluidEffect> {
        self.cache_reset(
            FLUID_DOMAIN_OUTDATED_DATA
                | FLUID_DOMAIN_OUTDATED_NOISE
                | FLUID_DOMAIN_OUTDATED_MESH
                | FLUID_DOMAIN_OUTDATED_PARTICLES
                | FLUID_DOMAIN_OUTDATED_GUIDE,
            false,
        )
    }

    fn domain_reset(&self, cache_effects: Vec<FluidEffect>) -> Vec<FluidEffect> {
        let mut effects = vec![FluidEffect::ModifierReset];
        effects.extend(cache_effects);
        effects.extend(self.update());
        effects
    }
    pub fn domain_data_reset(&self) -> Vec<FluidEffect> {
        self.domain_reset(self.datacache_reset())
    }
    pub fn domain_noise_reset(&self) -> Vec<FluidEffect> {
        self.domain_reset(self.noisecache_reset())
    }
    pub fn domain_mesh_reset(&self) -> Vec<FluidEffect> {
        self.domain_reset(self.meshcache_reset())
    }
    pub fn domain_particles_reset(&self) -> Vec<FluidEffect> {
        self.domain_reset(self.particlescache_reset())
    }
    pub fn reset_dependency(&self) -> Vec<FluidEffect> {
        let mut effects = vec![FluidEffect::ModifierReset];
        effects.extend(self.dependency_update());
        effects
    }

    pub fn parts_exists(&self, ptype: i32) -> bool {
        self.particle_systems.iter().any(|system| system.type_ == ptype)
    }

    fn parts_create(
        &mut self,
        settings_name: &str,
        parts_name: &str,
        psys_name: &str,
        psys_type: i32,
        effects: &mut Vec<FluidEffect>,
    ) {
        self.particle_systems.push(ParticleSystem {
            type_: psys_type,
            name: psys_name.to_string(),
            settings_name: settings_name.to_string(),
        });
        let _ = parts_name;
        effects.push(FluidEffect::ParticleSystemCreated {
            settings_name: settings_name.to_string(),
            name: psys_name.to_string(),
            type_: psys_type,
        });
        effects.push(FluidEffect::TagGeometry);
        effects.push(FluidEffect::RelationsUpdate);
    }

    fn parts_delete(&mut self, ptype: i32, effects: &mut Vec<FluidEffect>) {
        self.particle_systems.retain(|system| system.type_ != ptype);
        effects.push(FluidEffect::ParticleSystemDestroyed { type_: ptype });
        effects.push(FluidEffect::TagGeometry);
        effects.push(FluidEffect::RelationsUpdate);
    }

    /// Shared toggle behind the spray/bubble/foam/tracer updates: create on
    /// a mesh object when missing, delete otherwise, and mirror the flag.
    fn secondary_parts_update(
        &mut self,
        ptype: i32,
        particle_flag: i32,
        settings_name: &str,
        parts_name: &str,
        psys_name: &str,
    ) -> Vec<FluidEffect> {
        let mut effects = Vec::new();
        let exists = self.parts_exists(ptype);
        if self.is_mesh && !exists {
            self.parts_create(settings_name, parts_name, psys_name, ptype, &mut effects);
            self.domain.particle_type |= particle_flag;
        } else {
            self.parts_delete(ptype, &mut effects);
            self.domain.particle_type &= !particle_flag;
        }
        effects
    }

    pub fn spray_parts_update(&mut self) -> Vec<FluidEffect> {
        self.secondary_parts_update(
            PART_FLUID_SPRAY,
            FLUID_DOMAIN_PARTICLE_SPRAY,
            "SprayParticleSettings",
            "Spray",
            "Spray Particle System",
        )
    }
    pub fn bubble_parts_update(&mut self) -> Vec<FluidEffect> {
        self.secondary_parts_update(
            PART_FLUID_BUBBLE,
            FLUID_DOMAIN_PARTICLE_BUBBLE,
            "BubbleParticleSettings",
            "Bubbles",
            "Bubble Particle System",
        )
    }
    pub fn foam_parts_update(&mut self) -> Vec<FluidEffect> {
        self.secondary_parts_update(
            PART_FLUID_FOAM,
            FLUID_DOMAIN_PARTICLE_FOAM,
            "FoamParticleSettings",
            "Foam",
            "Foam Particle System",
        )
    }
    pub fn tracer_parts_update(&mut self) -> Vec<FluidEffect> {
        self.secondary_parts_update(
            PART_FLUID_TRACER,
            FLUID_DOMAIN_PARTICLE_TRACER,
            "TracerParticleSettings",
            "Tracers",
            "Tracer Particle System",
        )
    }

    /// FLIP particles only exist for liquid domains; switching to gas
    /// removes them and resets the domain data.
    pub fn flip_parts_update(&mut self) -> Vec<FluidEffect> {
        let mut effects = Vec::new();
        if self.domain.type_ != FLUID_DOMAIN_TYPE_LIQUID {
            self.parts_delete(PART_FLUID_FLIP, &mut effects);
            self.domain.particle_type &= !FLUID_DOMAIN_PARTICLE_FLIP;
            effects.extend(self.domain_data_reset());
            return effects;
        }
        let exists = self.parts_exists(PART_FLUID_FLIP);
        if self.is_mesh && !exists {
            self.parts_create(
                "LiquidParticleSettings",
                "Liquid",
                "Liquid Particle System",
                PART_FLUID_FLIP,
                &mut effects,
            );
            self.domain.particle_type |= FLUID_DOMAIN_PARTICLE_FLIP;
        } else {
            self.parts_delete(PART_FLUID_FLIP, &mut effects);
            self.domain.particle_type &= !FLUID_DOMAIN_PARTICLE_FLIP;
        }
        effects.extend(self.update());
        effects
    }

    /// `rna_Fluid_combined_export_update`: keep exactly the particle
    /// systems matching the combined-export mode, re-adding individual
    /// systems for enabled secondary types when leaving a combined mode.
    pub fn combined_export_update(&mut self) -> Vec<FluidEffect> {
        let mut effects = Vec::new();
        match self.domain.sndparticle_combined_export {
            SNDPARTICLE_COMBINED_EXPORT_OFF => {
                for ptype in [
                    PART_FLUID_SPRAYFOAM,
                    PART_FLUID_SPRAYBUBBLE,
                    PART_FLUID_FOAMBUBBLE,
                    PART_FLUID_SPRAYFOAMBUBBLE,
                ] {
                    self.parts_delete(ptype, &mut effects);
                }
                if self.domain.particle_type & FLUID_DOMAIN_PARTICLE_SPRAY != 0
                    && !self.parts_exists(PART_FLUID_SPRAY)
                {
                    effects.extend(self.spray_parts_update());
                }
                if self.domain.particle_type & FLUID_DOMAIN_PARTICLE_FOAM != 0
                    && !self.parts_exists(PART_FLUID_FOAM)
                {
                    effects.extend(self.foam_parts_update());
                }
                if self.domain.particle_type & FLUID_DOMAIN_PARTICLE_BUBBLE != 0
                    && !self.parts_exists(PART_FLUID_BUBBLE)
                {
                    effects.extend(self.bubble_parts_update());
                }
            }
            SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM => {
                if self.is_mesh && !self.parts_exists(PART_FLUID_SPRAYFOAM) {
                    self.parts_create(
                        "SprayFoamParticleSettings",
                        "Spray + Foam",
                        "Spray + Foam Particle System",
                        PART_FLUID_SPRAYFOAM,
                        &mut effects,
                    );
                    self.domain.particle_type |=
                        FLUID_DOMAIN_PARTICLE_SPRAY | FLUID_DOMAIN_PARTICLE_FOAM;
                    for ptype in [
                        PART_FLUID_SPRAY,
                        PART_FLUID_FOAM,
                        PART_FLUID_SPRAYBUBBLE,
                        PART_FLUID_FOAMBUBBLE,
                        PART_FLUID_SPRAYFOAMBUBBLE,
                    ] {
                        self.parts_delete(ptype, &mut effects);
                    }
                    if self.domain.particle_type & FLUID_DOMAIN_PARTICLE_BUBBLE != 0
                        && !self.parts_exists(PART_FLUID_BUBBLE)
                    {
                        effects.extend(self.bubble_parts_update());
                    }
                }
            }
            SNDPARTICLE_COMBINED_EXPORT_SPRAY_BUBBLE => {
                if self.is_mesh && !self.parts_exists(PART_FLUID_SPRAYBUBBLE) {
                    self.parts_create(
                        "SprayBubbleParticleSettings",
                        "Spray + Bubbles",
                        "Spray + Bubble Particle System",
                        PART_FLUID_SPRAYBUBBLE,
                        &mut effects,
                    );
                    self.domain.particle_type |=
                        FLUID_DOMAIN_PARTICLE_SPRAY | FLUID_DOMAIN_PARTICLE_BUBBLE;
                    for ptype in [
                        PART_FLUID_SPRAY,
                        PART_FLUID_BUBBLE,
                        PART_FLUID_SPRAYFOAM,
                        PART_FLUID_FOAMBUBBLE,
                        PART_FLUID_SPRAYFOAMBUBBLE,
                    ] {
                        self.parts_delete(ptype, &mut effects);
                    }
                    if self.domain.particle_type & FLUID_DOMAIN_PARTICLE_FOAM != 0
                        && !self.parts_exists(PART_FLUID_FOAM)
                    {
                        effects.extend(self.foam_parts_update());
                    }
                }
            }
            SNDPARTICLE_COMBINED_EXPORT_FOAM_BUBBLE => {
                if self.is_mesh && !self.parts_exists(PART_FLUID_FOAMBUBBLE) {
                    self.parts_create(
                        "FoamBubbleParticleSettings",
                        "Foam + Bubble Particles",
                        "Foam + Bubble Particle System",
                        PART_FLUID_FOAMBUBBLE,
                        &mut effects,
                    );
                    self.domain.particle_type |=
                        FLUID_DOMAIN_PARTICLE_FOAM | FLUID_DOMAIN_PARTICLE_BUBBLE;
                    for ptype in [
                        PART_FLUID_FOAM,
                        PART_FLUID_BUBBLE,
                        PART_FLUID_SPRAYFOAM,
                        PART_FLUID_SPRAYBUBBLE,
                        PART_FLUID_SPRAYFOAMBUBBLE,
                    ] {
                        self.parts_delete(ptype, &mut effects);
                    }
                    if self.domain.particle_type & FLUID_DOMAIN_PARTICLE_SPRAY != 0
                        && !self.parts_exists(PART_FLUID_SPRAY)
                    {
                        effects.extend(self.spray_parts_update());
                    }
                }
            }
            SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM_BUBBLE => {
                if self.is_mesh && !self.parts_exists(PART_FLUID_SPRAYFOAMBUBBLE) {
                    self.parts_create(
                        "SprayFoamBubbleParticleSettings",
                        "Spray + Foam + Bubbles",
                        "Spray + Foam + Bubble Particle System",
                        PART_FLUID_SPRAYFOAMBUBBLE,
                        &mut effects,
                    );
                    self.domain.particle_type |= FLUID_DOMAIN_PARTICLE_SPRAY
                        | FLUID_DOMAIN_PARTICLE_FOAM
                        | FLUID_DOMAIN_PARTICLE_BUBBLE;
                    for ptype in [
                        PART_FLUID_SPRAY,
                        PART_FLUID_FOAM,
                        PART_FLUID_BUBBLE,
                        PART_FLUID_SPRAYFOAM,
                        PART_FLUID_SPRAYBUBBLE,
                        PART_FLUID_FOAMBUBBLE,
                    ] {
                        self.parts_delete(ptype, &mut effects);
                    }
                }
            }
            _ => {
                // Upstream prints an error for unexpected values.
            }
        }
        effects
    }
}

impl FluidDomainSettings {
    /// Cache frame setters clamp against the opposite end.
    pub fn cache_startframe_set(&mut self, value: i32) {
        self.cache_frame_start = value.min(self.cache_frame_end);
    }
    pub fn cache_endframe_set(&mut self, value: i32) {
        self.cache_frame_end = value.max(self.cache_frame_start);
    }
    pub fn cachetype_mesh_set(&mut self, value: i32) {
        if value != self.cache_mesh_format {
            self.cache_mesh_format = value;
        }
    }
    pub fn cachetype_data_set(&mut self, value: i32) {
        if value != self.cache_data_format {
            self.cache_data_format = value;
        }
    }
    pub fn cachetype_particle_set(&mut self, value: i32) {
        if value != self.cache_particle_format {
            self.cache_particle_format = value;
        }
    }
    pub fn cachetype_noise_set(&mut self, value: i32) {
        if value != self.cache_noise_format {
            self.cache_noise_format = value;
        }
    }
    /// Changing the cache type clears the bake-state flags.
    pub fn cachetype_set(&mut self, value: i32) {
        if value != self.cache_type {
            self.cache_type = value;
            self.cache_flag = 0;
        }
    }

    /// Guide parent is only accepted when it has a fluid domain, whose
    /// resolution is copied; clearing the parent always works.
    pub fn guide_parent_set(&mut self, parent: Option<(&str, Option<[i32; 3]>)>) {
        match parent {
            Some((name, Some(res))) => {
                self.guide_parent_name = Some(name.to_string());
                self.guide_res = res;
            }
            Some((_, None)) => {}
            None => self.guide_parent_name = None,
        }
    }

    /// No-op when the directory is unchanged.
    pub fn cache_directory_set(&mut self, value: &str) -> bool {
        if self.cache_directory == value {
            return false;
        }
        self.cache_directory = value.to_string();
        true
    }

    /// Domain type setter plus field sanitising: a colour-ramp field that
    /// does not exist for the new type falls back to density/flags.
    pub fn domaintype_set(&mut self, value: i32) {
        self.type_ = value;
        let valid = coba_field_items(value).iter().any(|item| item.value == self.coba_field as i64);
        if !valid {
            self.coba_field = FLUID_DOMAIN_FIELD_FLAGS;
        }
    }

    /// Enabling the colour ramp allocates it when missing.
    pub fn use_color_ramp_set(&mut self, value: bool) {
        self.use_coba = value;
        if value && !self.coba_present {
            self.coba_present = true;
        }
    }

    fn use_noise(&self) -> bool {
        self.flags & FLUID_DOMAIN_USE_NOISE != 0
    }

    /// Density/flame/temperature grid length (noise resolution when the
    /// high-resolution noise grid is active).
    pub fn grid_length(&self) -> usize {
        let Some(grid) = &self.grid else { return 0 };
        if self.use_noise() {
            if grid.noise_density.is_empty() {
                return 0;
            }
            let res = grid.noise_res;
            (res[0] * res[1] * res[2]).max(0) as usize
        } else {
            if grid.density.is_empty() {
                return 0;
            }
            (self.res[0] * self.res[1] * self.res[2]).max(0) as usize
        }
    }
    pub fn color_grid_length(&self) -> usize {
        self.grid_length() * 4
    }
    /// Velocity is always low-resolution, three components per cell.
    pub fn velocity_grid_length(&self) -> usize {
        let Some(grid) = &self.grid else { return 0 };
        if grid.velocity_x.is_empty() || grid.velocity_y.is_empty() || grid.velocity_z.is_empty() {
            return 0;
        }
        3 * (self.res[0] * self.res[1] * self.res[2]).max(0) as usize
    }
    pub fn heat_grid_length(&self) -> usize {
        let Some(grid) = &self.grid else { return 0 };
        if grid.heat.is_empty() {
            return 0;
        }
        (self.res[0] * self.res[1] * self.res[2]).max(0) as usize
    }

    pub fn density_grid_get(&self) -> Vec<f32> {
        let size = self.grid_length();
        let Some(grid) = &self.grid else { return Vec::new() };
        let source = if self.use_noise() { &grid.noise_density } else { &grid.density };
        source.iter().take(size).copied().collect()
    }

    /// Interleaved (x, y, z) velocity per cell.
    pub fn velocity_grid_get(&self) -> Vec<f32> {
        let Some(grid) = &self.grid else { return Vec::new() };
        let cells = self.velocity_grid_length() / 3;
        let mut values = Vec::with_capacity(cells * 3);
        for index in 0..cells {
            values.push(grid.velocity_x.get(index).copied().unwrap_or(0.0));
            values.push(grid.velocity_y.get(index).copied().unwrap_or(0.0));
            values.push(grid.velocity_z.get(index).copied().unwrap_or(0.0));
        }
        values
    }

    /// Colour grid, falling back to the fixed active colour per cell.
    pub fn color_grid_get(&self) -> Vec<f32> {
        let size = self.grid_length();
        let Some(grid) = &self.grid else { return vec![0.0; size * 4] };
        let source = if self.use_noise() { &grid.noise_color_rgba } else { &grid.color_rgba };
        if source.is_empty() {
            let mut values = Vec::with_capacity(size * 4);
            for _ in 0..size {
                values.extend_from_slice(&[self.active_color[0], self.active_color[1], self.active_color[2], 1.0]);
            }
            values
        } else {
            source.iter().take(size * 4).copied().collect()
        }
    }

    pub fn flame_grid_get(&self) -> Vec<f32> {
        let size = self.grid_length();
        let Some(grid) = &self.grid else { return vec![0.0; size] };
        let source = if self.use_noise() { &grid.noise_flame } else { &grid.flame };
        let mut values: Vec<f32> = source.iter().take(size).copied().collect();
        values.resize(size, 0.0);
        values
    }

    /// Heat is scaled from the solver range to half range.
    pub fn heat_grid_get(&self) -> Vec<f32> {
        let size = self.heat_grid_length();
        let Some(grid) = &self.grid else { return vec![0.0; size] };
        let mut values: Vec<f32> = grid.heat.iter().take(size).map(|heat| heat * 0.5).collect();
        values.resize(size, 0.0);
        values
    }

    /// Temperature in the 0..1 range representing 0..1000K, derived from
    /// the flame grid between ignition and maximum temperature.
    pub fn temperature_grid_get(&self) -> Vec<f32> {
        let flame = self.flame_grid_get();
        let offset = self.flame_ignition;
        let scale = self.flame_max_temp - self.flame_ignition;
        flame
            .iter()
            .map(|value| if *value > 0.01 { offset + value * scale } else { 0.0 })
            .collect()
    }
}

impl FluidFlowSettings {
    pub fn flowsource_set(&mut self, value: i32) {
        if value != self.source {
            self.source = value;
        }
    }

    /// Switching to liquid forces mesh emission with no surface distance;
    /// leaving liquid restores a unit surface distance for gas emission.
    pub fn flowtype_set(&mut self, value: i32) {
        if value != self.type_ {
            let prev_value = self.type_;
            self.type_ = value;
            if value == FLUID_FLOW_TYPE_LIQUID {
                self.flowsource_set(FLUID_FLOW_SOURCE_MESH);
                self.surface_distance = 0.0;
            }
            if prev_value == FLUID_FLOW_TYPE_LIQUID {
                self.surface_distance = 1.0;
            }
        }
    }

    pub fn density_vgroup_get<'a>(&self, group_names: &'a [String]) -> &'a str {
        if self.vgroup_density < 0 {
            return "";
        }
        group_names.get(self.vgroup_density as usize).map_or("", String::as_str)
    }
    pub fn density_vgroup_length(&self, group_names: &[String]) -> usize {
        self.density_vgroup_get(group_names).len()
    }
    /// Unknown names clear the assignment, matching the name-index setter.
    pub fn density_vgroup_set(&mut self, group_names: &[String], value: &str) {
        self.vgroup_density = group_names
            .iter()
            .position(|name| name == value)
            .map_or(-1, |index| index as i32);
    }
    pub fn uvlayer_set(&mut self, value: &str) {
        self.uvlayer_name = value.to_string();
    }
}

impl FluidEffectorSettings {
    pub fn reset(&mut self) {
        self.flags |= FLUID_EFFECTOR_NEEDS_UPDATE;
    }
}

impl FluidFlowSettings {
    pub fn reset(&mut self) {
        self.flags |= FLUID_FLOW_NEEDS_UPDATE;
    }
}

fn item(value: i32, identifier: &'static str, name: &'static str, description: &'static str) -> EnumItem {
    EnumItem {
        value: value as i64,
        value_expr: "",
        identifier,
        icon: 0,
        icon_expr: "0",
        name,
        description,
        condition: "",
    }
}

/// `rna_Fluid_cachetype_mesh_itemf`.
pub fn cachetype_mesh_items() -> Vec<EnumItem> {
    vec![
        item(FLUID_DOMAIN_FILE_BIN_OBJECT, "BOBJECT", "Binary Object", "Binary object file format (.bobj.gz)"),
        item(FLUID_DOMAIN_FILE_OBJECT, "OBJECT", "Object", "Object file format (.obj)"),
    ]
}

/// `rna_Fluid_cachetype_volume_itemf`: OpenVDB only in OpenVDB builds, and
/// the deprecated raw format only when a current format already uses it.
pub fn cachetype_volume_items(
    with_openvdb: bool,
    cache_data_format: i32,
    cache_noise_format: i32,
) -> Vec<EnumItem> {
    let mut items = vec![item(FLUID_DOMAIN_FILE_UNI, "UNI", "Uni Cache", "Uni file format (.uni)")];
    if with_openvdb {
        items.push(item(FLUID_DOMAIN_FILE_OPENVDB, "OPENVDB", "OpenVDB", "OpenVDB file format (.vdb)"));
    }
    if cache_data_format == FLUID_DOMAIN_FILE_RAW || cache_noise_format == FLUID_DOMAIN_FILE_RAW {
        items.push(item(FLUID_DOMAIN_FILE_RAW, "RAW", "Raw Cache", "Raw file format (.raw)"));
    }
    items
}

/// `rna_Fluid_cachetype_particle_itemf`.
pub fn cachetype_particle_items() -> Vec<EnumItem> {
    vec![item(FLUID_DOMAIN_FILE_UNI, "UNI", "Uni Cache", "Uni file format")]
}

/// `rna_Fluid_cobafield_itemf`: common fields plus gas- or liquid-only ones.
pub fn coba_field_items(domain_type: i32) -> Vec<EnumItem> {
    let mut items = vec![
        item(FLUID_DOMAIN_FIELD_FLAGS, "FLAGS", "Flags", "Flag grid of the fluid domain"),
        item(FLUID_DOMAIN_FIELD_PRESSURE, "PRESSURE", "Pressure", "Pressure field of the fluid domain"),
        item(FLUID_DOMAIN_FIELD_VELOCITY_X, "VELOCITY_X", "X Velocity", "X component of the velocity field"),
        item(FLUID_DOMAIN_FIELD_VELOCITY_Y, "VELOCITY_Y", "Y Velocity", "Y component of the velocity field"),
        item(FLUID_DOMAIN_FIELD_VELOCITY_Z, "VELOCITY_Z", "Z Velocity", "Z component of the velocity field"),
        item(FLUID_DOMAIN_FIELD_FORCE_X, "FORCE_X", "X Force", "X component of the force field"),
        item(FLUID_DOMAIN_FIELD_FORCE_Y, "FORCE_Y", "Y Force", "Y component of the force field"),
        item(FLUID_DOMAIN_FIELD_FORCE_Z, "FORCE_Z", "Z Force", "Z component of the force field"),
    ];
    if domain_type == FLUID_DOMAIN_TYPE_GAS {
        items.extend([
            item(FLUID_DOMAIN_FIELD_COLOR_R, "COLOR_R", "Red", "Red component of the color field"),
            item(FLUID_DOMAIN_FIELD_COLOR_G, "COLOR_G", "Green", "Green component of the color field"),
            item(FLUID_DOMAIN_FIELD_COLOR_B, "COLOR_B", "Blue", "Blue component of the color field"),
            item(FLUID_DOMAIN_FIELD_DENSITY, "DENSITY", "Density", "Quantity of soot in the fluid"),
            item(FLUID_DOMAIN_FIELD_FLAME, "FLAME", "Flame", "Flame field"),
            item(FLUID_DOMAIN_FIELD_FUEL, "FUEL", "Fuel", "Fuel field"),
            item(FLUID_DOMAIN_FIELD_HEAT, "HEAT", "Heat", "Temperature of the fluid"),
        ]);
    } else if domain_type == FLUID_DOMAIN_TYPE_LIQUID {
        items.extend([
            item(FLUID_DOMAIN_FIELD_PHI, "PHI", "Fluid Level Set", "Level set representation of the fluid"),
            item(FLUID_DOMAIN_FIELD_PHI_IN, "PHI_IN", "Inflow Level Set", "Level set representation of the inflow"),
            item(FLUID_DOMAIN_FIELD_PHI_OUT, "PHI_OUT", "Outflow Level Set", "Level set representation of the outflow"),
            item(FLUID_DOMAIN_FIELD_PHI_OBSTACLE, "PHI_OBSTACLE", "Obstacle Level Set", "Level set representation of the obstacles"),
        ]);
    }
    items
}

/// `rna_Fluid_data_depth_itemf`: mini precision is liquid-only.
pub fn data_depth_items(domain_type: i32) -> Vec<EnumItem> {
    let mut items = vec![
        item(VDB_PRECISION_FULL_FLOAT, "32", "Full", "Use 32-bit floating-point numbers for all data"),
        item(VDB_PRECISION_HALF_FLOAT, "16", "Half", "Use 16-bit floating-point numbers for all data"),
    ];
    if domain_type == FLUID_DOMAIN_TYPE_LIQUID {
        items.push(item(
            VDB_PRECISION_MINI_FLOAT,
            "8",
            "Mini",
            "Use 8-bit floating-point numbers where possible, otherwise use 16-bit",
        ));
    }
    items
}

/// `rna_Fluid_flowsource_itemf`: particle emission is not offered for liquid.
pub fn flowsource_items(flow_type: i32) -> Vec<EnumItem> {
    let mut items = vec![item(
        FLUID_FLOW_SOURCE_MESH,
        "MESH",
        "Mesh",
        "Emit fluid from mesh surface or volume",
    )];
    if flow_type != FLUID_FLOW_TYPE_LIQUID {
        items.push(item(
            FLUID_FLOW_SOURCE_PARTICLES,
            "PARTICLES",
            "Particle System",
            "Emit smoke from particles",
        ));
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_tables_are_populated() {
        assert_eq!(STRUCTS.len(), 3);
        assert!(property("FluidDomainSettings", "cache_directory").is_some());
        assert!(properties_of("FluidFlowSettings").len() > 20);
        let table = enum_table("domain_types").unwrap();
        assert_eq!(table.by_identifier("GAS").unwrap().value, FLUID_DOMAIN_TYPE_GAS as i64);
        assert_eq!(table.by_identifier("LIQUID").unwrap().value, FLUID_DOMAIN_TYPE_LIQUID as i64);
    }

    #[test]
    fn cache_resets_carry_outdated_maps() {
        let mut object = FluidObject::default();
        object.domain.has_domain = true;
        let effects = object.datacache_reset();
        assert!(effects.contains(&FluidEffect::CacheFree(
            FLUID_DOMAIN_OUTDATED_DATA
                | FLUID_DOMAIN_OUTDATED_NOISE
                | FLUID_DOMAIN_OUTDATED_MESH
                | FLUID_DOMAIN_OUTDATED_PARTICLES
                | FLUID_DOMAIN_OUTDATED_GUIDE
        )));
        object.domain.cache_type = FLUID_DOMAIN_CACHE_MODULAR;
        let effects = object.datacache_reset();
        assert!(!effects.iter().any(|effect| matches!(effect, FluidEffect::CacheFree(map) if map & FLUID_DOMAIN_OUTDATED_GUIDE != 0)));
    }

    #[test]
    fn secondary_particles_toggle() {
        let mut object = FluidObject { is_mesh: true, ..FluidObject::default() };
        object.spray_parts_update();
        assert!(object.parts_exists(PART_FLUID_SPRAY));
        assert_ne!(object.domain.particle_type & FLUID_DOMAIN_PARTICLE_SPRAY, 0);
        object.spray_parts_update();
        assert!(!object.parts_exists(PART_FLUID_SPRAY));
        assert_eq!(object.domain.particle_type & FLUID_DOMAIN_PARTICLE_SPRAY, 0);
    }

    #[test]
    fn flip_particles_require_liquid() {
        let mut object = FluidObject { is_mesh: true, ..FluidObject::default() };
        object.flip_parts_update();
        assert!(!object.parts_exists(PART_FLUID_FLIP));
        object.domain.type_ = FLUID_DOMAIN_TYPE_LIQUID;
        object.flip_parts_update();
        assert!(object.parts_exists(PART_FLUID_FLIP));
    }

    #[test]
    fn combined_export_switches_systems() {
        let mut object = FluidObject { is_mesh: true, ..FluidObject::default() };
        object.domain.sndparticle_combined_export = SNDPARTICLE_COMBINED_EXPORT_SPRAY_FOAM;
        object.combined_export_update();
        assert!(object.parts_exists(PART_FLUID_SPRAYFOAM));
        assert!(!object.parts_exists(PART_FLUID_SPRAY));
        object.domain.sndparticle_combined_export = SNDPARTICLE_COMBINED_EXPORT_OFF;
        object.combined_export_update();
        assert!(!object.parts_exists(PART_FLUID_SPRAYFOAM));
        assert!(object.parts_exists(PART_FLUID_SPRAY));
        assert!(object.parts_exists(PART_FLUID_FOAM));
    }

    #[test]
    fn cache_frame_and_type_setters() {
        let mut domain = FluidDomainSettings::default();
        domain.cache_startframe_set(999);
        assert_eq!(domain.cache_frame_start, domain.cache_frame_end);
        domain.cache_flag = 7;
        domain.cachetype_set(FLUID_DOMAIN_CACHE_MODULAR);
        assert_eq!(domain.cache_flag, 0);
        assert!(!domain.cache_directory_set(""));
        assert!(domain.cache_directory_set("//cache"));
    }

    #[test]
    fn dynamic_item_lists() {
        assert_eq!(cachetype_mesh_items().len(), 2);
        assert_eq!(cachetype_volume_items(false, 0, 0).len(), 1);
        assert_eq!(cachetype_volume_items(true, FLUID_DOMAIN_FILE_RAW, 0).len(), 3);
        assert!(coba_field_items(FLUID_DOMAIN_TYPE_GAS)
            .iter()
            .any(|item| item.identifier == "DENSITY"));
        assert!(coba_field_items(FLUID_DOMAIN_TYPE_LIQUID)
            .iter()
            .any(|item| item.identifier == "PHI"));
        assert_eq!(data_depth_items(FLUID_DOMAIN_TYPE_LIQUID).len(), 3);
        assert_eq!(flowsource_items(FLUID_FLOW_TYPE_LIQUID).len(), 1);
        assert_eq!(flowsource_items(FLUID_FLOW_TYPE_SMOKE).len(), 2);
    }

    #[test]
    fn flow_type_switch_adjusts_emission() {
        let mut flow = FluidFlowSettings {
            type_: FLUID_FLOW_TYPE_SMOKE,
            source: FLUID_FLOW_SOURCE_PARTICLES,
            surface_distance: 1.0,
            ..FluidFlowSettings::default()
        };
        flow.flowtype_set(FLUID_FLOW_TYPE_LIQUID);
        assert_eq!(flow.source, FLUID_FLOW_SOURCE_MESH);
        assert_eq!(flow.surface_distance, 0.0);
        flow.flowtype_set(FLUID_FLOW_TYPE_FIRE);
        assert_eq!(flow.surface_distance, 1.0);
    }

    #[test]
    fn grid_accessors() {
        let mut domain = FluidDomainSettings { res: [2, 1, 1], ..FluidDomainSettings::default() };
        domain.grid = Some(GridData {
            density: vec![0.5, 1.0],
            velocity_x: vec![1.0, 2.0],
            velocity_y: vec![3.0, 4.0],
            velocity_z: vec![5.0, 6.0],
            heat: vec![2.0, -2.0],
            flame: vec![0.0, 1.0],
            ..GridData::default()
        });
        domain.flame_ignition = 0.1;
        domain.flame_max_temp = 1.0;
        assert_eq!(domain.grid_length(), 2);
        assert_eq!(domain.velocity_grid_get(), vec![1.0, 3.0, 5.0, 2.0, 4.0, 6.0]);
        assert_eq!(domain.heat_grid_get(), vec![1.0, -1.0]);
        assert_eq!(domain.temperature_grid_get(), vec![0.0, 1.0]);
        assert_eq!(domain.color_grid_get().len(), 8);
    }
}
