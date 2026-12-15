//! F-Curve, keyframe, F-Modifier and driver RNA definitions, ported from
//! `source/blender/makesrna/intern/rna_fcurve.cc` (upstream commit 7d892b4e).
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
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_fcurve.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 2835;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: real RNA runtime/depsgraph/notifiers returned as UpdateTags; driver expression compilation, authoritative simple-expression test and variable-type target rebuild live in the BKE driver runtime; evaluate is a piecewise-linear stand-in (Bezier interpolation, extrapolation and F-Modifier stacking in the animation runtime); handle recalculation is simplified (auto/auto-clamped solving upstream); channelbag group ownership is supplied by the caller; enum tables defined in other files are referenced by name only";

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
    StructDef { name: "FModifierGenerator", base: "FModifier", label: "Generator F-Modifier", description: "Deterministically generate values for the modified F-Curve", sdna: "FMod_Generator:data", flags: &[] },
    StructDef { name: "FModifierFunctionGenerator", base: "FModifier", label: "Built-In Function F-Modifier", description: "Generate values using a built-in function", sdna: "FMod_FunctionGenerator:data", flags: &[] },
    StructDef { name: "FModifierEnvelopeControlPoint", base: "", label: "Envelope Control Point", description: "Control point for envelope F-Modifier", sdna: "FCM_EnvelopeData", flags: &[] },
    StructDef { name: "FModifierEnvelopeControlPoints", base: "", label: "Control Points", description: "Control points defining the shape of the envelope", sdna: "FModifier", flags: &[] },
    StructDef { name: "FModifierEnvelope", base: "FModifier", label: "Envelope F-Modifier", description: "Scale the values of the modified F-Curve", sdna: "FMod_Envelope:data", flags: &[] },
    StructDef { name: "FModifierCycles", base: "FModifier", label: "Cycles F-Modifier", description: "Repeat the values of the modified F-Curve", sdna: "FMod_Cycles:data", flags: &[] },
    StructDef { name: "FModifierLimits", base: "FModifier", label: "Limit F-Modifier", description: "Limit the time/value ranges of the modified F-Curve", sdna: "FMod_Limits:data", flags: &[] },
    StructDef { name: "FModifierNoise", base: "FModifier", label: "Noise F-Modifier", description: "Give randomness to the modified F-Curve", sdna: "FMod_Noise:data", flags: &[] },
    StructDef { name: "FModifierStepped", base: "FModifier", label: "Stepped Interpolation F-Modifier", description: "Hold each interpolated value from the F-Curve for several frames without changing the timing", sdna: "FMod_Stepped:data", flags: &[] },
    StructDef { name: "FModifierSmooth", base: "FModifier", label: "Smooth F-Modifier", description: "Smooth curve using Gaussian smoothing", sdna: "FMod_Smooth:data", flags: &[] },
    StructDef { name: "FModifier", base: "", label: "F-Modifier", description: "Modifier for values of F-Curve", sdna: "", flags: &["refine_func(\"rna_FModifierType_refine\")"] },
    StructDef { name: "DriverTarget", base: "", label: "Driver Target", description: "Source of input values for driver variables", sdna: "", flags: &[] },
    StructDef { name: "DriverVariable", base: "", label: "Driver Variable", description: "Variable from some source/target for driver relationship", sdna: "DriverVar", flags: &[] },
    StructDef { name: "ChannelDriverVariables", base: "", label: "ChannelDriver Variables", description: "Collection of channel driver Variables", sdna: "ChannelDriver", flags: &[] },
    StructDef { name: "Driver", base: "", label: "Driver", description: "Driver for the value of a setting based on an external value", sdna: "ChannelDriver", flags: &["icon(ICON_DRIVER)"] },
    StructDef { name: "FCurveSample", base: "", label: "F-Curve Sample", description: "Sample point for F-Curve", sdna: "FPoint", flags: &[] },
    StructDef { name: "Keyframe", base: "", label: "Keyframe", description: "Bézier curve point with two handles defining a Keyframe on an F-Curve", sdna: "BezTriple", flags: &[] },
    StructDef { name: "FCurveModifiers", base: "", label: "F-Curve Modifiers", description: "Collection of F-Curve Modifiers", sdna: "FCurve", flags: &[] },
    StructDef { name: "FCurveKeyframePoints", base: "", label: "Keyframe Points", description: "Collection of keyframe points", sdna: "FCurve", flags: &[] },
    StructDef { name: "FCurve", base: "", label: "F-Curve", description: "F-Curve defining values of a period of time", sdna: "", flags: &["icon(ICON_ANIM_DATA)", "path_func(\"rna_FCurve_path\")"] },
];

pub static PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "FModifierGenerator", kind: "bool", identifier: "use_additive", extra: &[], label: "Additive", description: "Values generated by this modifier are applied on top of the existing values instead of overwriting them", sdna: "sdna:flag:FCM_GENERATOR_ADDITIVE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierGenerator", kind: "enum", identifier: "mode", extra: &[], label: "Mode", description: "Type of generator to use", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "generator_mode_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_verify_data_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierGenerator", kind: "int", identifier: "poly_order", extra: &[], label: "Polynomial Order", description: "The highest power of 'x' for this polynomial (number of coefficients - 1)", sdna: "", range: "1, 100", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_verify_data_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierGenerator", kind: "float_array", identifier: "coefficients", extra: &["32"], label: "Coefficients", description: "Coefficients for 'x' (starting from lowest power of x^0)", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_verify_data_update\"", funcs: "\"rna_FModifierGenerator_coefficients_get\", \"rna_FModifierGenerator_coefficients_set\"", flags: &["overridable_library", "dynamic(\"rna_FModifierGenerator_coefficients_get_length\")"] },
    PropDef { struct_name: "FModifierFunctionGenerator", kind: "float", identifier: "amplitude", extra: &[], label: "Amplitude", description: "Scale factor determining the maximum/minimum values", sdna: "", range: "", soft_range: "", default_value: "1.0", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierFunctionGenerator", kind: "float", identifier: "phase_multiplier", extra: &[], label: "Phase Multiplier", description: "Scale factor determining the 'speed' of the function", sdna: "", range: "", soft_range: "", default_value: "1.0", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierFunctionGenerator", kind: "float", identifier: "phase_offset", extra: &[], label: "Phase Offset", description: "Constant factor to offset time by for function", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierFunctionGenerator", kind: "float", identifier: "value_offset", extra: &[], label: "Value Offset", description: "Constant factor to offset values by", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierFunctionGenerator", kind: "bool", identifier: "use_additive", extra: &[], label: "Additive", description: "Values generated by this modifier are applied on top of the existing values instead of overwriting them", sdna: "sdna:flag:FCM_GENERATOR_ADDITIVE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierFunctionGenerator", kind: "enum", identifier: "function_type", extra: &[], label: "Type", description: "Type of built-in function to use", sdna: "sdna:type", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_type_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierEnvelopeControlPoint", kind: "float", identifier: "min", extra: &[], label: "Minimum Value", description: "Lower bound of envelope at this control-point", sdna: "sdna:min", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierEnvelopeControlPoint", kind: "float", identifier: "max", extra: &[], label: "Maximum Value", description: "Upper bound of envelope at this control-point", sdna: "sdna:max", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierEnvelopeControlPoint", kind: "float", identifier: "frame", extra: &["PROP_TIME"], label: "Frame", description: "Frame this control-point occurs on", sdna: "sdna:time", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierEnvelope", kind: "collection", identifier: "control_points", extra: &[], label: "Control Points", description: "Control points defining the shape of the envelope", sdna: "sdna:data:totvert", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "FModifierEnvelopeControlPoint", update: "", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierEnvelope", kind: "float", identifier: "reference_value", extra: &[], label: "Reference Value", description: "Value that envelope's influence is centered around / based on", sdna: "sdna:midval", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierEnvelope", kind: "float", identifier: "default_min", extra: &[], label: "Default Minimum", description: "Lower distance from Reference Value for 1:1 default influence", sdna: "sdna:min", range: "", soft_range: "", default_value: "-1.0", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierEnvelope", kind: "float", identifier: "default_max", extra: &[], label: "Default Maximum", description: "Upper distance from Reference Value for 1:1 default influence", sdna: "sdna:max", range: "", soft_range: "", default_value: "1.0", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierCycles", kind: "enum", identifier: "mode_before", extra: &[], label: "Before Mode", description: "Cycling mode to use before first keyframe", sdna: "sdna:before_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_type_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierCycles", kind: "int", identifier: "cycles_before", extra: &[], label: "Before Cycles", description: "Maximum number of cycles to allow before first keyframe (0 = infinite)", sdna: "sdna:before_cycles", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierCycles", kind: "enum", identifier: "mode_after", extra: &[], label: "After Mode", description: "Cycling mode to use after last keyframe", sdna: "sdna:after_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_type_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierCycles", kind: "int", identifier: "cycles_after", extra: &[], label: "After Cycles", description: "Maximum number of cycles to allow after last keyframe (0 = infinite)", sdna: "sdna:after_cycles", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierLimits", kind: "bool", identifier: "use_min_x", extra: &[], label: "Minimum X", description: "Use the minimum X value", sdna: "sdna:flag:FCM_LIMIT_XMIN", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierLimits", kind: "bool", identifier: "use_min_y", extra: &[], label: "Minimum Y", description: "Use the minimum Y value", sdna: "sdna:flag:FCM_LIMIT_YMIN", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierLimits", kind: "bool", identifier: "use_max_x", extra: &[], label: "Maximum X", description: "Use the maximum X value", sdna: "sdna:flag:FCM_LIMIT_XMAX", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierLimits", kind: "bool", identifier: "use_max_y", extra: &[], label: "Maximum Y", description: "Use the maximum Y value", sdna: "sdna:flag:FCM_LIMIT_YMAX", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierLimits", kind: "float", identifier: "min_x", extra: &[], label: "Minimum X", description: "Lowest X value to allow", sdna: "sdna:rect.xmin", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "nullptr, \"rna_FModifierLimits_minx_set\", \"rna_FModifierLimits_minx_range\"", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierLimits", kind: "float", identifier: "min_y", extra: &[], label: "Minimum Y", description: "Lowest Y value to allow", sdna: "sdna:rect.ymin", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "nullptr, \"rna_FModifierLimits_miny_set\", \"rna_FModifierLimits_miny_range\"", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierLimits", kind: "float", identifier: "max_x", extra: &[], label: "Maximum X", description: "Highest X value to allow", sdna: "sdna:rect.xmax", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "nullptr, \"rna_FModifierLimits_maxx_set\", \"rna_FModifierLimits_maxx_range\"", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierLimits", kind: "float", identifier: "max_y", extra: &[], label: "Maximum Y", description: "Highest Y value to allow", sdna: "sdna:rect.ymax", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "nullptr, \"rna_FModifierLimits_maxy_set\", \"rna_FModifierLimits_maxy_range\"", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierNoise", kind: "enum", identifier: "blend_type", extra: &[], label: "Blend Type", description: "Method of modifying the existing F-Curve", sdna: "sdna:modification", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_modification_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierNoise", kind: "float", identifier: "scale", extra: &[], label: "Scale", description: "Scaling (in time) of the noise", sdna: "sdna:size", range: "", soft_range: "", default_value: "1.0", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierNoise", kind: "float", identifier: "strength", extra: &[], label: "Strength", description: "Amplitude of the noise - the amount that it modifies the underlying curve", sdna: "sdna:strength", range: "", soft_range: "", default_value: "1.0", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library", "translation_context(BLT_I18NCONTEXT_AMOUNT)"] },
    PropDef { struct_name: "FModifierNoise", kind: "float", identifier: "phase", extra: &[], label: "Phase", description: "A random seed for the noise effect", sdna: "sdna:phase", range: "", soft_range: "", default_value: "1.0", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierNoise", kind: "float", identifier: "offset", extra: &[], label: "Offset", description: "Time offset for the noise effect", sdna: "sdna:offset", range: "", soft_range: "", default_value: "0.0", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierNoise", kind: "float", identifier: "lacunarity", extra: &[], label: "Lacunarity", description: "Gap between successive frequencies. Depth needs to be greater than 0 for this to have an effect", sdna: "sdna:lacunarity", range: "", soft_range: "", default_value: "2.0", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierNoise", kind: "float", identifier: "roughness", extra: &[], label: "Roughness", description: "Amount of high frequency detail. Depth needs to be greater than 0 for this to have an effect", sdna: "sdna:roughness", range: "", soft_range: "", default_value: "0.5", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierNoise", kind: "int", identifier: "depth", extra: &["PROP_UNSIGNED"], label: "Depth", description: "Amount of fine level detail present in the noise", sdna: "sdna:depth", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierNoise", kind: "bool", identifier: "use_legacy_noise", extra: &[], label: "Legacy Noise", description: "Use the legacy way of generating noise. Has the issue that it can produce values outside of -1/1", sdna: "sdna:legacy_noise:1", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierStepped", kind: "float", identifier: "frame_step", extra: &[], label: "Step Size", description: "Number of frames to hold each value", sdna: "sdna:step_size", range: "", soft_range: "", default_value: "2.0", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierStepped", kind: "float", identifier: "frame_offset", extra: &[], label: "Offset", description: "Reference number of frames before frames get held (use to get hold for '1-3' vs '5-7' holding patterns)", sdna: "sdna:offset", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierStepped", kind: "bool", identifier: "use_frame_start", extra: &[], label: "Use Start Frame", description: "Restrict modifier to only act after its 'start' frame", sdna: "sdna:flag:FCM_STEPPED_NO_BEFORE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierStepped", kind: "bool", identifier: "use_frame_end", extra: &[], label: "Use End Frame", description: "Restrict modifier to only act before its 'end' frame", sdna: "sdna:flag:FCM_STEPPED_NO_AFTER", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierStepped", kind: "float", identifier: "frame_start", extra: &[], label: "Start Frame", description: "Frame that modifier's influence starts (if applicable)", sdna: "sdna:start_frame", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "nullptr, \"rna_FModifierStepped_frame_start_set\", \"rna_FModifierStepped_start_frame_range\"", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierStepped", kind: "float", identifier: "frame_end", extra: &[], label: "End Frame", description: "Frame that modifier's influence ends (if applicable)", sdna: "sdna:end_frame", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "nullptr, \"rna_FModifierStepped_frame_end_set\", \"rna_FModifierStepped_end_frame_range\"", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierSmooth", kind: "float", identifier: "sigma", extra: &["PROP_TIME"], label: "Sigma", description: "The shape of the Gaussian distribution in frames. Lower values will increase sharpness across the Filter Width.", sdna: "sdna:sigma", range: "0.1, 100.0", soft_range: "0.1, 2.0", default_value: "", step: "0.05", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifierSmooth", kind: "int", identifier: "filter_width", extra: &["PROP_TIME"], label: "Filter Width", description: "The number of frames to average around each keyframe. Higher values allow more smoothing, but will decrease performance.", sdna: "sdna:filter_width", range: "1, 32", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifier", kind: "string", identifier: "name", extra: &[], label: "Name", description: "F-Curve Modifier name", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_OBJECT | ND_MODIFIER | NA_RENAME", funcs: "nullptr, nullptr, \"rna_fModifier_name_set\"", flags: &["name_property"] },
    PropDef { struct_name: "FModifier", kind: "enum", identifier: "type", extra: &[], label: "Type", description: "F-Curve Modifier Type", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_fmodifier_type_items", struct_type: "", update: "", funcs: "", flags: &["editable(false)", "translation_context(BLT_I18NCONTEXT_ID_ACTION)"] },
    PropDef { struct_name: "FModifier", kind: "bool", identifier: "show_expanded", extra: &[], label: "Expanded", description: "F-Curve Modifier's panel is expanded in UI", sdna: "sdna:ui_expand_flag", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "nullptr, \"rna_FModifier_show_expanded_set\"", flags: &["no_deg_update", "icon(ICON_RIGHTARROW, 1)"] },
    PropDef { struct_name: "FModifier", kind: "bool", identifier: "mute", extra: &[], label: "Enabled", description: "Enable F-Curve modifier evaluation", sdna: "sdna:flag:FMODIFIER_FLAG_MUTED", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library", "icon(ICON_CHECKBOX_HLT, -1)"] },
    PropDef { struct_name: "FModifier", kind: "bool", identifier: "is_valid", extra: &[], label: "Disabled", description: "F-Curve Modifier has invalid settings and will not be evaluated", sdna: "sdna_negative:flag:FMODIFIER_FLAG_DISABLED", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_FModifier_update\"", funcs: "", flags: &["editable(false)"] },
    PropDef { struct_name: "FModifier", kind: "bool", identifier: "active", extra: &[], label: "Active", description: "F-Curve modifier will show settings in the editor", sdna: "sdna:flag:FMODIFIER_FLAG_ACTIVE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_FModifier_active_update\"", funcs: "nullptr, \"rna_FModifier_active_set\"", flags: &["overridable_library", "icon(ICON_RADIOBUT_OFF, 1)"] },
    PropDef { struct_name: "FModifier", kind: "bool", identifier: "use_restricted_range", extra: &[], label: "Restrict Frame Range", description: "F-Curve Modifier is only applied for the specified frame range to help mask off effects in order to chain them", sdna: "sdna:flag:FMODIFIER_FLAG_RANGERESTRICT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifier", kind: "float", identifier: "frame_start", extra: &[], label: "Start Frame", description: "Frame that modifier's influence starts (if Restrict Frame Range is in use)", sdna: "sdna:sfra", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_FModifier_update\"", funcs: "nullptr, \"rna_FModifier_start_frame_set\", \"rna_FModifier_start_frame_range\"", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifier", kind: "float", identifier: "frame_end", extra: &[], label: "End Frame", description: "Frame that modifier's influence ends (if Restrict Frame Range is in use)", sdna: "sdna:efra", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_FModifier_update\"", funcs: "nullptr, \"rna_FModifier_end_frame_set\", \"rna_FModifier_end_frame_range\"", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifier", kind: "float", identifier: "blend_in", extra: &[], label: "Blend In", description: "Number of frames from start frame for influence to take effect", sdna: "sdna:blendin", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_FModifier_update\"", funcs: "nullptr, nullptr, \"rna_FModifier_blending_range\"", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifier", kind: "float", identifier: "blend_out", extra: &[], label: "Blend Out", description: "Number of frames from end frame for influence to fade out", sdna: "sdna:blendout", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_FModifier_update\"", funcs: "nullptr, nullptr, \"rna_FModifier_blending_range\"", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifier", kind: "bool", identifier: "use_influence", extra: &[], label: "Use Influence", description: "F-Curve Modifier's effects will be tempered by a default factor", sdna: "sdna:flag:FMODIFIER_FLAG_USEINFLUENCE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FModifier", kind: "float", identifier: "influence", extra: &["PROP_FACTOR"], label: "Influence", description: "Amount of influence F-Curve Modifier will have when not fading in/out", sdna: "sdna:influence", range: "0.0f, 1.0f", soft_range: "", default_value: "1.0f", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_FModifier_update\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "DriverTarget", kind: "pointer", identifier: "id", extra: &[], label: "ID", description: "ID-block that the specific property used can be found from (id_type property must be set first)", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "ID", update: "\"rna_DriverTarget_update_data\"", funcs: "nullptr, \"rna_DriverTarget_id_set\", \"rna_DriverTarget_id_typef\"", flags: &["editable", "id_refcount(false)", "overridable_library", "editable_func(\"rna_DriverTarget_id_editable\")"] },
    PropDef { struct_name: "DriverTarget", kind: "enum", identifier: "id_type", extra: &[], label: "ID Type", description: "Type of ID-block that can be used", sdna: "sdna:idtype", range: "", soft_range: "", default_value: "ID_OB", step: "", precision: "", items: "rna_enum_id_type_items", struct_type: "", update: "\"rna_DriverTarget_update_data\"", funcs: "nullptr, \"rna_DriverTarget_id_type_set\"", flags: &["editable_func(\"rna_DriverTarget_id_type_editable\")", "translation_context(BLT_I18NCONTEXT_ID_ID)"] },
    PropDef { struct_name: "DriverTarget", kind: "string", identifier: "data_path", extra: &[], label: "Data Path", description: "RNA Path (from ID-block) to property used", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "\"rna_DriverTarget_update_data\"", funcs: "\"rna_DriverTarget_RnaPath_get\", \"rna_DriverTarget_RnaPath_length\", \"rna_DriverTarget_RnaPath_set\"", flags: &[] },
    PropDef { struct_name: "DriverTarget", kind: "string", identifier: "bone_target", extra: &[], label: "Bone Name", description: "Name of PoseBone to use as target", sdna: "sdna:pchan_name", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "\"rna_DriverTarget_update_data\"", funcs: "", flags: &[] },
    PropDef { struct_name: "DriverTarget", kind: "enum", identifier: "transform_type", extra: &[], label: "Type", description: "Driver variable type", sdna: "sdna:transChan", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_trans_chan_items", struct_type: "", update: "\"rna_DriverTarget_update_data\"", funcs: "", flags: &[] },
    PropDef { struct_name: "DriverTarget", kind: "enum", identifier: "rotation_mode", extra: &[], label: "Rotation Mode", description: "Mode for calculating rotation channel values", sdna: "sdna:rotation_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_driver_target_rotation_mode_items", struct_type: "", update: "\"rna_DriverTarget_update_data\"", funcs: "", flags: &[] },
    PropDef { struct_name: "DriverTarget", kind: "enum", identifier: "transform_space", extra: &[], label: "Transform Space", description: "Space in which transforms are used", sdna: "sdna_bitflag:flag", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_local_space_items", struct_type: "", update: "\"rna_DriverTarget_update_data\"", funcs: "", flags: &[] },
    PropDef { struct_name: "DriverTarget", kind: "enum", identifier: "context_property", extra: &[], label: "Context Property", description: "Type of a context-dependent data-block to access property from", sdna: "sdna:context_property", range: "", soft_range: "", default_value: "DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE", step: "", precision: "", items: "rna_enum_driver_target_context_property_items", struct_type: "", update: "\"rna_DriverTarget_update_data\"", funcs: "", flags: &[] },
    PropDef { struct_name: "DriverTarget", kind: "bool", identifier: "use_fallback_value", extra: &[], label: "Use Fallback", description: "Use the fallback value if the data path cannot be resolved, instead of failing to evaluate the driver", sdna: "sdna:options:DTAR_OPTION_USE_FALLBACK", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "\"rna_DriverTarget_update_data\"", funcs: "", flags: &[] },
    PropDef { struct_name: "DriverTarget", kind: "float", identifier: "fallback_value", extra: &[], label: "Fallback", description: "The value to use if the data path cannot be resolved", sdna: "sdna:fallback_value", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "\"rna_DriverTarget_update_data\"", funcs: "", flags: &[] },
    PropDef { struct_name: "DriverTarget", kind: "bool", identifier: "is_fallback_used", extra: &[], label: "Is Fallback Used", description: "Indicates that the most recent variable evaluation used the fallback value", sdna: "sdna:flag:DTAR_FLAG_FALLBACK_USED", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &["editable(false)"] },
    PropDef { struct_name: "DriverVariable", kind: "string", identifier: "name", extra: &[], label: "Name", description: "Name to use in scripted expressions/functions (no spaces or dots are allowed, and must start with a letter)", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "\"rna_DriverVariable_update_name\"", funcs: "nullptr, nullptr, \"rna_DriverVariable_name_set\"", flags: &["name_property"] },
    PropDef { struct_name: "DriverVariable", kind: "enum", identifier: "type", extra: &[], label: "Type", description: "Driver variable type", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_type_items", struct_type: "", update: "\"rna_DriverVariable_update_data\"", funcs: "nullptr, \"rna_DriverVariable_type_set\"", flags: &[] },
    PropDef { struct_name: "DriverVariable", kind: "collection", identifier: "targets", extra: &[], label: "Targets", description: "Sources of input data for evaluating this variable", sdna: "sdna:targets:num_targets", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "DriverTarget", update: "", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "DriverVariable", kind: "bool", identifier: "is_name_valid", extra: &[], label: "Is Name Valid", description: "Is this a valid name for a driver variable", sdna: "sdna_negative:flag:DVAR_FLAG_INVALID_NAME", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &["editable(false)"] },
    PropDef { struct_name: "Driver", kind: "enum", identifier: "type", extra: &[], label: "Type", description: "Driver type", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_type_items", struct_type: "", update: "\"rna_ChannelDriver_update_data\"", funcs: "", flags: &[] },
    PropDef { struct_name: "Driver", kind: "string", identifier: "expression", extra: &[], label: "Expression", description: "Expression to use for Scripted Expression", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "\"rna_ChannelDriver_update_expr\"", funcs: "", flags: &[] },
    PropDef { struct_name: "Driver", kind: "collection", identifier: "variables", extra: &[], label: "Variables", description: "Properties acting as inputs for this driver", sdna: "sdna:variables", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "DriverVariable", update: "", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "Driver", kind: "bool", identifier: "use_self", extra: &[], label: "Use Self", description: "Include a 'self' variable in the name-space, so drivers can easily reference the data being modified (object, bone, etc...)", sdna: "sdna:flag:DRIVER_FLAG_USE_SELF", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "Driver", kind: "bool", identifier: "is_valid", extra: &[], label: "Invalid", description: "Driver could not be evaluated in past, so should be skipped", sdna: "sdna_negative:flag:DRIVER_FLAG_INVALID", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "Driver", kind: "bool", identifier: "is_simple_expression", extra: &[], label: "Simple Expression", description: "The scripted expression can be evaluated without using the full Python interpreter", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_ChannelDriver_is_simple_expression_get\"", flags: &["editable(false)"] },
    PropDef { struct_name: "FCurveSample", kind: "bool", identifier: "select", extra: &[], label: "Select", description: "Selection status", sdna: "sdna:flag:1", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_SELECTED", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurveSample", kind: "float_array", identifier: "co", extra: &["2", "PROP_COORDS"], label: "Point", description: "Point coordinates", sdna: "sdna:vec", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED", funcs: "", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "bool", identifier: "select_left_handle", extra: &[], label: "Handle 1 selected", description: "Left handle selection status", sdna: "sdna:f1:SELECT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_SELECTED", funcs: "", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "bool", identifier: "select_right_handle", extra: &[], label: "Handle 2 selected", description: "Right handle selection status", sdna: "sdna:f3:SELECT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_SELECTED", funcs: "", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "bool", identifier: "select_control_point", extra: &[], label: "Select", description: "Control point selection status", sdna: "sdna:f2:SELECT", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_SELECTED", funcs: "", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "enum", identifier: "handle_left_type", extra: &[], label: "Left Handle Type", description: "Handle types", sdna: "sdna:h1", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_keyframe_handle_type_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_Keyframe_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "enum", identifier: "handle_right_type", extra: &[], label: "Right Handle Type", description: "Handle types", sdna: "sdna:h2", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_keyframe_handle_type_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_Keyframe_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "enum", identifier: "interpolation", extra: &[], label: "Interpolation", description: "Interpolation method to use for segment of the F-Curve from this Keyframe until the next Keyframe", sdna: "sdna:ipo", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_beztriple_interpolation_mode_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_Keyframe_update\"", funcs: "", flags: &["translation_context(BLT_I18NCONTEXT_ID_ACTION)"] },
    PropDef { struct_name: "Keyframe", kind: "enum", identifier: "type", extra: &[], label: "Type", description: "Type of keyframe (for visual purposes only)", sdna: "sdna:hide", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_beztriple_keyframe_type_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_Keyframe_update\"", funcs: "", flags: &["translation_context(BLT_I18NCONTEXT_ID_ACTION)"] },
    PropDef { struct_name: "Keyframe", kind: "enum", identifier: "easing", extra: &[], label: "Easing", description: "Which ends of the segment between this and the next keyframe easing interpolation is applied to", sdna: "sdna:easing", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_beztriple_interpolation_easing_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_Keyframe_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "float", identifier: "back", extra: &[], label: "Back", description: "Amount of overshoot for 'back' easing", sdna: "sdna:back", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_Keyframe_update\"", funcs: "", flags: &["translation_context(BLT_I18NCONTEXT_ID_ACTION)"] },
    PropDef { struct_name: "Keyframe", kind: "float", identifier: "amplitude", extra: &[], label: "Amplitude", description: "Amount to boost elastic bounces for 'elastic' easing", sdna: "sdna:amplitude", range: "0.0f, FLT_MAX", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_Keyframe_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "float", identifier: "period", extra: &[], label: "Period", description: "Time between bounces for elastic easing", sdna: "sdna:period", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME_PROP, \"rna_Keyframe_update\"", funcs: "", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "float_array", identifier: "handle_left", extra: &["2", "PROP_COORDS"], label: "Left Handle", description: "Coordinates of the left handle (before the control point)", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_Keyframe_update\"", funcs: "\"rna_FKeyframe_handle1_get\", \"rna_FKeyframe_handle1_set\"", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "float_array", identifier: "co", extra: &["2", "PROP_COORDS"], label: "Control Point", description: "Coordinates of the control point", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_Keyframe_update\"", funcs: "\"rna_FKeyframe_ctrlpoint_get\", \"rna_FKeyframe_ctrlpoint_set\"", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "float_array", identifier: "co_ui", extra: &["2", "PROP_COORDS"], label: "Control Point", description: "Coordinates of the control point. Note: Changing this value also updates the handles similar to using the graph editor transform operator", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_Keyframe_update\"", funcs: "\"rna_FKeyframe_ctrlpoint_get\", \"rna_FKeyframe_ctrlpoint_ui_set\"", flags: &[] },
    PropDef { struct_name: "Keyframe", kind: "float_array", identifier: "handle_right", extra: &["2", "PROP_COORDS"], label: "Right Handle", description: "Coordinates of the right handle (after the control point)", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_Keyframe_update\"", funcs: "\"rna_FKeyframe_handle2_get\", \"rna_FKeyframe_handle2_set\"", flags: &[] },
    PropDef { struct_name: "FCurveModifiers", kind: "pointer", identifier: "active", extra: &[], label: "Active F-Curve Modifier", description: "Active F-Curve Modifier", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "FModifier", update: "", funcs: "\"rna_FCurve_active_modifier_get\", \"rna_FCurve_active_modifier_set\"", flags: &["overridable_library", "editable"] },
    PropDef { struct_name: "FCurve", kind: "enum", identifier: "extrapolation", extra: &[], label: "Extrapolation", description: "Method used for evaluating value of F-Curve outside first and last keyframes", sdna: "sdna:extend", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_mode_extend_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FCurve_update_data\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "pointer", identifier: "driver", extra: &[], label: "Driver", description: "Channel Driver (only set for Driver F-Curves)", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "", flags: &["overridable_library", "editable(false)"] },
    PropDef { struct_name: "FCurve", kind: "pointer", identifier: "group", extra: &[], label: "Group", description: "Action Group that this F-Curve belongs to", sdna: "sdna:grp", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION", funcs: "nullptr, \"rna_FCurve_group_set\"", flags: &["editable", "no_ownership"] },
    PropDef { struct_name: "FCurve", kind: "string", identifier: "data_path", extra: &[], label: "Data Path", description: "RNA Path to property affected by F-Curve", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION, \"rna_FCurve_update_data_relations\"", funcs: "\"rna_FCurve_RnaPath_get\", \"rna_FCurve_RnaPath_length\", \"rna_FCurve_RnaPath_set\"", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "int", identifier: "array_index", extra: &["PROP_UNSIGNED"], label: "RNA Array Index", description: "Index to the specific property affected by F-Curve if applicable", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION, \"rna_FCurve_update_data_relations\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "enum", identifier: "color_mode", extra: &[], label: "Color Mode", description: "Method used to determine color of F-Curve in Graph Editor", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "prop_mode_color_items", struct_type: "", update: "NC_ANIMATION", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "float_array", identifier: "color", extra: &["3", "PROP_COLOR_GAMMA"], label: "Color", description: "Color of the F-Curve in the Graph Editor", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "bool", identifier: "select", extra: &[], label: "Select", description: "F-Curve is selected for editing", sdna: "sdna:flag:FCURVE_SELECTED", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_SELECTED", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "bool", identifier: "lock", extra: &[], label: "Lock", description: "F-Curve's settings cannot be edited", sdna: "sdna:flag:FCURVE_PROTECTED", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_ANIMCHAN | NA_EDITED", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "bool", identifier: "mute", extra: &[], label: "Muted", description: "Disable F-Curve evaluation", sdna: "sdna:flag:FCURVE_MUTED", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_ANIMCHAN | NA_EDITED, \"rna_FCurve_update_eval\"", funcs: "", flags: &["overridable_library"] },
    PropDef { struct_name: "FCurve", kind: "bool", identifier: "use_modifiers", extra: &[], label: "Use Modifiers", description: "Enable F-Curve modifier evaluation for the whole F-Curve", sdna: "sdna_negative:flag:FCURVE_MOD_OFF", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_ANIMATION | ND_ANIMCHAN | NA_EDITED, \"rna_FCurve_update_eval\"", funcs: "", flags: &["overridable_library", "icon(ICON_MODIFIER_OFF, 1)"] },
    PropDef { struct_name: "FCurve", kind: "bool", identifier: "hide", extra: &[], label: "Hide", description: "F-Curve and its keyframes are hidden in the Graph Editor graphs", sdna: "sdna_negative:flag:FCURVE_VISIBLE", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "NC_SPACE | ND_SPACE_GRAPH", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "enum", identifier: "auto_smoothing", extra: &[], label: "Auto Handle Smoothing", description: "Algorithm used to compute automatic handles", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "rna_enum_fcurve_auto_smoothing_items", struct_type: "", update: "NC_ANIMATION | ND_KEYFRAME | NA_EDITED, \"rna_FCurve_update_data\"", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "bool", identifier: "is_valid", extra: &[], label: "Valid", description: "Deprecated, always true (resolve the data path to check if it is valid)", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_FCurve_is_valid_get\", \"rna_FCurve_is_valid_set\"", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "bool", identifier: "is_empty", extra: &[], label: "Empty", description: "True if the curve contributes no animation due to lack of keyframes or useful modifiers, and should be deleted", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "", update: "", funcs: "\"rna_FCurve_is_empty_get\"", flags: &["editable(false)"] },
    PropDef { struct_name: "FCurve", kind: "collection", identifier: "sampled_points", extra: &[], label: "Sampled Points", description: "Sampled animation data", sdna: "sdna:fpt:totvert", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "FCurveSample", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "collection", identifier: "keyframe_points", extra: &[], label: "Keyframes", description: "User-editable keyframes", sdna: "sdna:bezt:totvert", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "Keyframe", update: "", funcs: "", flags: &[] },
    PropDef { struct_name: "FCurve", kind: "collection", identifier: "modifiers", extra: &[], label: "Modifiers", description: "Modifiers affecting the shape of the F-Curve", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", items: "", struct_type: "FModifier", update: "", funcs: "", flags: &[] },
];

pub static FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "FModifierEnvelopeControlPoints", identifier: "add", impl_name: "rna_FModifierEnvelope_points_add", description: "Add a control point to a FModifierEnvelope", flags: &["use_self_id", "use_main", "use_reports"], params: &[ParamDef { kind: "float", identifier: "frame", extra: &[], label: "", description: "Frame to add this control-point", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["step(1)", "required"] }, ParamDef { kind: "pointer", identifier: "point", extra: &[], label: "", description: "Newly created control-point", range: "", soft_range: "", default_value: "", items: "", struct_type: "FModifierEnvelopeControlPoint", flags: &["never_null", "function_return"] }] },
    FunctionDef { struct_name: "FModifierEnvelopeControlPoints", identifier: "remove", impl_name: "rna_FModifierEnvelope_points_remove", description: "Remove a control-point from an FModifierEnvelope", flags: &["use_self_id", "use_main", "use_reports"], params: &[ParamDef { kind: "pointer", identifier: "point", extra: &[], label: "", description: "Control-point to remove", range: "", soft_range: "", default_value: "", items: "", struct_type: "FModifierEnvelopeControlPoint", flags: &["never_null", "required", "rna_pointer"] }] },
    FunctionDef { struct_name: "ChannelDriverVariables", identifier: "new", impl_name: "rna_Driver_new_variable", description: "Add a new variable for the driver", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "var", extra: &[], label: "", description: "Newly created Driver Variable", range: "", soft_range: "", default_value: "", items: "", struct_type: "DriverVariable", flags: &["never_null", "function_return"] }] },
    FunctionDef { struct_name: "ChannelDriverVariables", identifier: "remove", impl_name: "rna_Driver_remove_variable", description: "Remove an existing variable from the driver", flags: &["use_reports"], params: &[ParamDef { kind: "pointer", identifier: "variable", extra: &[], label: "", description: "Variable to remove from the driver", range: "", soft_range: "", default_value: "", items: "", struct_type: "DriverVariable", flags: &["never_null", "required", "rna_pointer_ref"] }] },
    FunctionDef { struct_name: "FCurveModifiers", identifier: "new", impl_name: "rna_FCurve_modifiers_new", description: "Add a constraint to this object", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "fmodifier", extra: &[], label: "", description: "New fmodifier", range: "", soft_range: "", default_value: "", items: "", struct_type: "FModifier", flags: &["function_return"] }, ParamDef { kind: "enum", identifier: "type", extra: &[], label: "", description: "Constraint type to add", range: "", soft_range: "", default_value: "1", items: "rna_enum_fmodifier_type_items", struct_type: "", flags: &["required"] }] },
    FunctionDef { struct_name: "FCurveModifiers", identifier: "remove", impl_name: "rna_FCurve_modifiers_remove", description: "Remove a modifier from this F-Curve", flags: &["use_reports"], params: &[ParamDef { kind: "pointer", identifier: "modifier", extra: &[], label: "", description: "Removed modifier", range: "", soft_range: "", default_value: "", items: "", struct_type: "FModifier", flags: &["never_null", "required", "rna_pointer_ref"] }] },
    FunctionDef { struct_name: "FCurveKeyframePoints", identifier: "insert", impl_name: "rna_FKeyframe_points_insert", description: "Add a keyframe point to a F-Curve", flags: &["use_self_id", "use_main"], params: &[ParamDef { kind: "float", identifier: "frame", extra: &[], label: "", description: "X Value of this keyframe point", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["step(1)", "required"] }, ParamDef { kind: "float", identifier: "value", extra: &[], label: "", description: "Y Value of this keyframe point", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["step(1)", "required"] }, ParamDef { kind: "enum_flag", identifier: "options", extra: &[], label: "", description: "Keyframe options", range: "", soft_range: "", default_value: "", items: "keyframe_flag_items", struct_type: "", flags: &[] }, ParamDef { kind: "enum", identifier: "keyframe_type", extra: &[], label: "", description: "Type of keyframe to insert", range: "", soft_range: "", default_value: "BEZT_KEYTYPE_KEYFRAME", items: "rna_enum_beztriple_keyframe_type_items", struct_type: "", flags: &[] }, ParamDef { kind: "pointer", identifier: "keyframe", extra: &[], label: "", description: "Newly created keyframe", range: "", soft_range: "", default_value: "", items: "", struct_type: "Keyframe", flags: &["function_return"] }] },
    FunctionDef { struct_name: "FCurveKeyframePoints", identifier: "add", impl_name: "rna_FKeyframe_points_add", description: "Add a keyframe point to a F-Curve", flags: &["use_self_id", "use_main"], params: &[ParamDef { kind: "int", identifier: "count", extra: &[], label: "Number", description: "Number of points to add to the spline", range: "0, INT_MAX", soft_range: "", default_value: "1", items: "", struct_type: "", flags: &["required"] }] },
    FunctionDef { struct_name: "FCurveKeyframePoints", identifier: "remove", impl_name: "rna_FKeyframe_points_remove", description: "Remove keyframe from an F-Curve", flags: &["use_self_id", "use_main", "use_reports"], params: &[ParamDef { kind: "pointer", identifier: "keyframe", extra: &[], label: "", description: "Keyframe to remove", range: "", soft_range: "", default_value: "", items: "", struct_type: "Keyframe", flags: &["never_null", "required", "rna_pointer_ref"] }, ParamDef { kind: "bool", identifier: "fast", extra: &[], label: "Fast", description: "Fast keyframe removal to avoid recalculating the curve each time", range: "", soft_range: "", default_value: "", items: "", struct_type: "", flags: &[] }] },
    FunctionDef { struct_name: "FCurveKeyframePoints", identifier: "clear", impl_name: "rna_FKeyframe_points_clear", description: "Remove all keyframes from an F-Curve", flags: &["use_self_id", "use_main"], params: &[] },
    FunctionDef { struct_name: "FCurveKeyframePoints", identifier: "sort", impl_name: "rna_FKeyframe_points_sort", description: "Ensure all keyframe points are chronologically sorted", flags: &["use_self_id", "use_main"], params: &[] },
    FunctionDef { struct_name: "FCurveKeyframePoints", identifier: "deduplicate", impl_name: "rna_FKeyframe_points_deduplicate", description: "Ensure there are no duplicate keys. Assumes that the points have already been sorted", flags: &["use_self_id", "use_main"], params: &[] },
    FunctionDef { struct_name: "FCurveKeyframePoints", identifier: "handles_recalc", impl_name: "rna_FKeyframe_points_handles_recalc", description: "Update handles after modifications to the keyframe points, to update things like auto-clamping", flags: &["use_self_id", "use_main"], params: &[] },
    FunctionDef { struct_name: "FCurve", identifier: "evaluate", impl_name: "evaluate_fcurve", description: "", flags: &[], params: &[ParamDef { kind: "float", identifier: "frame", extra: &[], label: "Frame", description: "Evaluate F-Curve at given frame", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "1.0f", items: "", struct_type: "", flags: &["step(1)", "required"] }, ParamDef { kind: "float", identifier: "value", extra: &[], label: "Value", description: "Value of F-Curve specific frame", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["step(1)", "function_return"] }] },
    FunctionDef { struct_name: "FCurve", identifier: "update", impl_name: "rna_FCurve_update_data_ex", description: "Ensure keyframes are sorted in chronological order and handles are set correctly", flags: &["use_self_id", "use_main"], params: &[] },
    FunctionDef { struct_name: "FCurve", identifier: "range", impl_name: "rna_FCurve_range", description: "Get the time extents for F-Curve", flags: &[], params: &[ParamDef { kind: "float_array", identifier: "range", extra: &["2", "PROP_XYZ"], label: "Range", description: "Min/Max values", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", items: "", struct_type: "", flags: &["step(1)", "function_output"] }] },
    FunctionDef { struct_name: "FCurve", identifier: "update_autoflags", impl_name: "update_autoflags_fcurve", description: "", flags: &[], params: &[ParamDef { kind: "pointer", identifier: "data", extra: &[], label: "Data", description: "Data containing the property controlled by given FCurve", range: "", soft_range: "", default_value: "", items: "", struct_type: "AnyType", flags: &["never_null", "required", "rna_pointer"] }] },
];

pub static ENUM_TABLES: &[EnumTable] = &[
    EnumTable { name: "rna_enum_fmodifier_type_items", items: &[EnumItem { value: 0, value_expr: "FMODIFIER_TYPE_NULL", identifier: "NULL", icon: 0, icon_expr: "0", name: "Invalid", description: "", condition: "" }, EnumItem { value: 1, value_expr: "FMODIFIER_TYPE_GENERATOR", identifier: "GENERATOR", icon: 0, icon_expr: "0", name: "Generator", description: "Generate a curve using a factorized or expanded polynomial", condition: "" }, EnumItem { value: 2, value_expr: "FMODIFIER_TYPE_FN_GENERATOR", identifier: "FNGENERATOR", icon: 0, icon_expr: "0", name: "Built-In Function", description: "Generate a curve using standard math functions such as sin and cos", condition: "" }, EnumItem { value: 3, value_expr: "FMODIFIER_TYPE_ENVELOPE", identifier: "ENVELOPE", icon: 0, icon_expr: "0", name: "Envelope", description: "Reshape F-Curve values, e.g. change amplitude of movements", condition: "" }, EnumItem { value: 4, value_expr: "FMODIFIER_TYPE_CYCLES", identifier: "CYCLES", icon: 0, icon_expr: "0", name: "Cycles", description: "Cyclic extend/repeat keyframe sequence", condition: "" }, EnumItem { value: 5, value_expr: "FMODIFIER_TYPE_NOISE", identifier: "NOISE", icon: 0, icon_expr: "0", name: "Noise", description: "Add pseudo-random noise on top of F-Curves", condition: "" }, EnumItem { value: 8, value_expr: "FMODIFIER_TYPE_LIMITS", identifier: "LIMITS", icon: 0, icon_expr: "0", name: "Limits", description: "Restrict maximum and minimum values of F-Curve", condition: "" }, EnumItem { value: 9, value_expr: "FMODIFIER_TYPE_STEPPED", identifier: "STEPPED", icon: 0, icon_expr: "0", name: "Stepped Interpolation", description: "Snap values to nearest grid step, e.g. for a stop-motion look", condition: "" }, EnumItem { value: 10, value_expr: "FMODIFIER_TYPE_SMOOTH", identifier: "SMOOTH", icon: 0, icon_expr: "0", name: "Smooth (Gaussian)", description: "Smooth curve using Gaussian smoothing", condition: "" }] },
    EnumTable { name: "rna_enum_fcurve_auto_smoothing_items", items: &[EnumItem { value: 0, value_expr: "FCURVE_SMOOTH_NONE", identifier: "NONE", icon: 0, icon_expr: "0", name: "None", description: "Automatic handles only take immediately adjacent keys into account", condition: "" }, EnumItem { value: 1, value_expr: "FCURVE_SMOOTH_CONT_ACCEL", identifier: "CONT_ACCEL", icon: 0, icon_expr: "0", name: "Continuous Acceleration", description: "Automatic handles are adjusted to avoid jumps in acceleration, resulting in smoother curves. However, key changes may affect interpolation over a larger stretch of the curve.", condition: "" }] },
    EnumTable { name: "rna_enum_beztriple_keyframe_type_items", items: &[EnumItem { value: 0, value_expr: "BEZT_KEYTYPE_KEYFRAME", identifier: "KEYFRAME", icon: 622, icon_expr: "ICON_KEYTYPE_KEYFRAME_VEC", name: "Keyframe", description: "Normal keyframe, e.g. for key poses", condition: "" }, EnumItem { value: 2, value_expr: "BEZT_KEYTYPE_BREAKDOWN", identifier: "BREAKDOWN", icon: 623, icon_expr: "ICON_KEYTYPE_BREAKDOWN_VEC", name: "Breakdown", description: "A breakdown pose, e.g. for transitions between key poses", condition: "" }, EnumItem { value: 4, value_expr: "BEZT_KEYTYPE_MOVEHOLD", identifier: "MOVING_HOLD", icon: 626, icon_expr: "ICON_KEYTYPE_MOVING_HOLD_VEC", name: "Moving Hold", description: "A keyframe that is part of a moving hold", condition: "" }, EnumItem { value: 1, value_expr: "BEZT_KEYTYPE_EXTREME", identifier: "EXTREME", icon: 624, icon_expr: "ICON_KEYTYPE_EXTREME_VEC", name: "Extreme", description: "An \"extreme\" pose, or some other purpose as needed", condition: "" }, EnumItem { value: 3, value_expr: "BEZT_KEYTYPE_JITTER", identifier: "JITTER", icon: 625, icon_expr: "ICON_KEYTYPE_JITTER_VEC", name: "Jitter", description: "A filler or baked keyframe for keying on ones, or some other purpose as needed", condition: "" }, EnumItem { value: 5, value_expr: "BEZT_KEYTYPE_GENERATED", identifier: "GENERATED", icon: 627, icon_expr: "ICON_KEYTYPE_GENERATED_VEC", name: "Generated", description: "A key generated automatically by a tool, not manually created", condition: "" }] },
    EnumTable { name: "rna_enum_beztriple_interpolation_easing_items", items: &[EnumItem { value: 0, value_expr: "BEZT_IPO_EASE_AUTO", identifier: "AUTO", icon: 354, icon_expr: "ICON_IPO_EASE_IN_OUT", name: "Automatic Easing", description: "Easing type is chosen automatically based on what the type of interpolation used (e.g. Ease In for transitional types, and Ease Out for dynamic effects)", condition: "" }, EnumItem { value: 1, value_expr: "BEZT_IPO_EASE_IN", identifier: "EASE_IN", icon: 355, icon_expr: "ICON_IPO_EASE_IN", name: "Ease In", description: "Only on the end closest to the next keyframe", condition: "" }, EnumItem { value: 2, value_expr: "BEZT_IPO_EASE_OUT", identifier: "EASE_OUT", icon: 356, icon_expr: "ICON_IPO_EASE_OUT", name: "Ease Out", description: "Only on the end closest to the first keyframe", condition: "" }, EnumItem { value: 3, value_expr: "BEZT_IPO_EASE_IN_OUT", identifier: "EASE_IN_OUT", icon: 354, icon_expr: "ICON_IPO_EASE_IN_OUT", name: "Ease In and Out", description: "Segment between both keyframes", condition: "" }] },
    EnumTable { name: "rna_enum_driver_target_rotation_mode_items", items: &[EnumItem { value: 0, value_expr: "DTAR_ROTMODE_AUTO", identifier: "AUTO", icon: 0, icon_expr: "0", name: "Auto Euler", description: "Euler using the rotation order of the target", condition: "" }, EnumItem { value: 1, value_expr: "DTAR_ROTMODE_EULER_XYZ", identifier: "XYZ", icon: 0, icon_expr: "0", name: "XYZ Euler", description: "Euler using the XYZ rotation order", condition: "" }, EnumItem { value: 2, value_expr: "DTAR_ROTMODE_EULER_XZY", identifier: "XZY", icon: 0, icon_expr: "0", name: "XZY Euler", description: "Euler using the XZY rotation order", condition: "" }, EnumItem { value: 3, value_expr: "DTAR_ROTMODE_EULER_YXZ", identifier: "YXZ", icon: 0, icon_expr: "0", name: "YXZ Euler", description: "Euler using the YXZ rotation order", condition: "" }, EnumItem { value: 4, value_expr: "DTAR_ROTMODE_EULER_YZX", identifier: "YZX", icon: 0, icon_expr: "0", name: "YZX Euler", description: "Euler using the YZX rotation order", condition: "" }, EnumItem { value: 5, value_expr: "DTAR_ROTMODE_EULER_ZXY", identifier: "ZXY", icon: 0, icon_expr: "0", name: "ZXY Euler", description: "Euler using the ZXY rotation order", condition: "" }, EnumItem { value: 6, value_expr: "DTAR_ROTMODE_EULER_ZYX", identifier: "ZYX", icon: 0, icon_expr: "0", name: "ZYX Euler", description: "Euler using the ZYX rotation order", condition: "" }, EnumItem { value: 7, value_expr: "DTAR_ROTMODE_QUATERNION", identifier: "QUATERNION", icon: 0, icon_expr: "0", name: "Quaternion", description: "Quaternion rotation", condition: "" }, EnumItem { value: 8, value_expr: "DTAR_ROTMODE_SWING_TWIST_X", identifier: "SWING_TWIST_X", icon: 0, icon_expr: "0", name: "Swing and X Twist", description: "Decompose into a swing rotation to aim the X axis, followed by twist around it", condition: "" }, EnumItem { value: 9, value_expr: "DTAR_ROTMODE_SWING_TWIST_Y", identifier: "SWING_TWIST_Y", icon: 0, icon_expr: "0", name: "Swing and Y Twist", description: "Decompose into a swing rotation to aim the Y axis, followed by twist around it", condition: "" }, EnumItem { value: 10, value_expr: "DTAR_ROTMODE_SWING_TWIST_Z", identifier: "SWING_TWIST_Z", icon: 0, icon_expr: "0", name: "Swing and Z Twist", description: "Decompose into a swing rotation to aim the Z axis, followed by twist around it", condition: "" }] },
    EnumTable { name: "rna_enum_driver_target_context_property_items", items: &[EnumItem { value: 0, value_expr: "DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE", identifier: "ACTIVE_SCENE", icon: 0, icon_expr: "ICON_NONE", name: "Active Scene", description: "Currently evaluating scene", condition: "" }, EnumItem { value: 1, value_expr: "DTAR_CONTEXT_PROPERTY_ACTIVE_VIEW_LAYER", identifier: "ACTIVE_VIEW_LAYER", icon: 0, icon_expr: "ICON_NONE", name: "Active View Layer", description: "Currently evaluating view layer", condition: "" }] },
    EnumTable { name: "generator_mode_items", items: &[EnumItem { value: 0, value_expr: "FCM_GENERATOR_POLYNOMIAL", identifier: "POLYNOMIAL", icon: 0, icon_expr: "0", name: "Expanded Polynomial", description: "", condition: "" }, EnumItem { value: 1, value_expr: "FCM_GENERATOR_POLYNOMIAL_FACTORISED", identifier: "POLYNOMIAL_FACTORISED", icon: 0, icon_expr: "0", name: "Factorized Polynomial", description: "", condition: "" }] },
    EnumTable { name: "prop_type_items", items: &[EnumItem { value: 0, value_expr: "0", identifier: "SIN", icon: 0, icon_expr: "0", name: "Sine", description: "", condition: "" }, EnumItem { value: 1, value_expr: "1", identifier: "COS", icon: 0, icon_expr: "0", name: "Cosine", description: "", condition: "" }, EnumItem { value: 2, value_expr: "2", identifier: "TAN", icon: 0, icon_expr: "0", name: "Tangent", description: "", condition: "" }, EnumItem { value: 3, value_expr: "3", identifier: "SQRT", icon: 0, icon_expr: "0", name: "Square Root", description: "", condition: "" }, EnumItem { value: 4, value_expr: "4", identifier: "LN", icon: 0, icon_expr: "0", name: "Natural Logarithm", description: "", condition: "" }, EnumItem { value: 5, value_expr: "5", identifier: "SINC", icon: 0, icon_expr: "0", name: "Normalized Sine", description: "sin(x) / x", condition: "" }] },
    EnumTable { name: "prop_type_items#2", items: &[EnumItem { value: 0, value_expr: "FCM_EXTRAPOLATE_NONE", identifier: "NONE", icon: 0, icon_expr: "0", name: "No Cycles", description: "Don't do anything", condition: "" }, EnumItem { value: 1, value_expr: "FCM_EXTRAPOLATE_CYCLIC", identifier: "REPEAT", icon: 0, icon_expr: "0", name: "Repeat Motion", description: "Repeat keyframe range as-is", condition: "" }, EnumItem { value: 2, value_expr: "FCM_EXTRAPOLATE_CYCLIC_OFFSET", identifier: "REPEAT_OFFSET", icon: 0, icon_expr: "0", name: "Repeat with Offset", description: "Repeat keyframe range, but with offset based on gradient between start and end values", condition: "" }, EnumItem { value: 3, value_expr: "FCM_EXTRAPOLATE_MIRROR", identifier: "MIRROR", icon: 0, icon_expr: "0", name: "Repeat Mirrored", description: "Alternate between forward and reverse playback of keyframe range", condition: "" }] },
    EnumTable { name: "prop_modification_items", items: &[EnumItem { value: 0, value_expr: "FCM_NOISE_MODIF_REPLACE", identifier: "REPLACE", icon: 0, icon_expr: "0", name: "Replace", description: "", condition: "" }, EnumItem { value: 1, value_expr: "FCM_NOISE_MODIF_ADD", identifier: "ADD", icon: 0, icon_expr: "0", name: "Add", description: "", condition: "" }, EnumItem { value: 2, value_expr: "FCM_NOISE_MODIF_SUBTRACT", identifier: "SUBTRACT", icon: 0, icon_expr: "0", name: "Subtract", description: "", condition: "" }, EnumItem { value: 3, value_expr: "FCM_NOISE_MODIF_MULTIPLY", identifier: "MULTIPLY", icon: 0, icon_expr: "0", name: "Multiply", description: "", condition: "" }] },
    EnumTable { name: "prop_trans_chan_items", items: &[EnumItem { value: 0, value_expr: "DTAR_TRANSCHAN_LOCX", identifier: "LOC_X", icon: 0, icon_expr: "0", name: "X Location", description: "", condition: "" }, EnumItem { value: 1, value_expr: "DTAR_TRANSCHAN_LOCY", identifier: "LOC_Y", icon: 0, icon_expr: "0", name: "Y Location", description: "", condition: "" }, EnumItem { value: 2, value_expr: "DTAR_TRANSCHAN_LOCZ", identifier: "LOC_Z", icon: 0, icon_expr: "0", name: "Z Location", description: "", condition: "" }, EnumItem { value: 3, value_expr: "DTAR_TRANSCHAN_ROTX", identifier: "ROT_X", icon: 0, icon_expr: "0", name: "X Rotation", description: "", condition: "" }, EnumItem { value: 4, value_expr: "DTAR_TRANSCHAN_ROTY", identifier: "ROT_Y", icon: 0, icon_expr: "0", name: "Y Rotation", description: "", condition: "" }, EnumItem { value: 5, value_expr: "DTAR_TRANSCHAN_ROTZ", identifier: "ROT_Z", icon: 0, icon_expr: "0", name: "Z Rotation", description: "", condition: "" }, EnumItem { value: 10, value_expr: "DTAR_TRANSCHAN_ROTW", identifier: "ROT_W", icon: 0, icon_expr: "0", name: "W Rotation", description: "", condition: "" }, EnumItem { value: 6, value_expr: "DTAR_TRANSCHAN_SCALEX", identifier: "SCALE_X", icon: 0, icon_expr: "0", name: "X Scale", description: "", condition: "" }, EnumItem { value: 7, value_expr: "DTAR_TRANSCHAN_SCALEY", identifier: "SCALE_Y", icon: 0, icon_expr: "0", name: "Y Scale", description: "", condition: "" }, EnumItem { value: 8, value_expr: "DTAR_TRANSCHAN_SCALEZ", identifier: "SCALE_Z", icon: 0, icon_expr: "0", name: "Z Scale", description: "", condition: "" }, EnumItem { value: 9, value_expr: "DTAR_TRANSCHAN_SCALE_AVG", identifier: "SCALE_AVG", icon: 0, icon_expr: "0", name: "Average Scale", description: "", condition: "" }] },
    EnumTable { name: "prop_local_space_items", items: &[EnumItem { value: 0, value_expr: "0", identifier: "WORLD_SPACE", icon: 0, icon_expr: "0", name: "World Space", description: "Transforms include effects of parenting/restpose and constraints", condition: "" }, EnumItem { value: 4, value_expr: "DTAR_FLAG_LOCALSPACE", identifier: "TRANSFORM_SPACE", icon: 0, icon_expr: "0", name: "Transform Space", description: "Transforms don't include parenting/restpose or constraints", condition: "" }, EnumItem { value: 12, value_expr: "DTAR_FLAG_LOCALSPACE | DTAR_FLAG_LOCAL_CONSTS", identifier: "LOCAL_SPACE", icon: 0, icon_expr: "0", name: "Local Space", description: "Transforms include effects of constraints but not parenting/restpose", condition: "" }] },
    EnumTable { name: "prop_type_items#3", items: &[EnumItem { value: 0, value_expr: "DVAR_TYPE_SINGLE_PROP", identifier: "SINGLE_PROP", icon: 189, icon_expr: "ICON_RNA", name: "Single Property", description: "Use the value from some RNA property", condition: "" }, EnumItem { value: 3, value_expr: "DVAR_TYPE_TRANSFORM_CHAN", identifier: "TRANSFORMS", icon: 72, icon_expr: "ICON_DRIVER_TRANSFORM", name: "Transform Channel", description: "Final transformation value of object or bone", condition: "" }, EnumItem { value: 1, value_expr: "DVAR_TYPE_ROT_DIFF", identifier: "ROTATION_DIFF", icon: 71, icon_expr: "ICON_DRIVER_ROTATIONAL_DIFFERENCE", name: "Rotational Difference", description: "Use the angle between two bones", condition: "" }, EnumItem { value: 2, value_expr: "DVAR_TYPE_LOC_DIFF", identifier: "LOC_DIFF", icon: 70, icon_expr: "ICON_DRIVER_DISTANCE", name: "Distance", description: "Distance between two bones or objects", condition: "" }, EnumItem { value: 4, value_expr: "DVAR_TYPE_CONTEXT_PROP", identifier: "CONTEXT_PROP", icon: 189, icon_expr: "ICON_RNA", name: "Context Property", description: "Use the value from some RNA property within the current evaluation context", condition: "" }] },
    EnumTable { name: "prop_type_items#4", items: &[EnumItem { value: 0, value_expr: "DRIVER_TYPE_AVERAGE", identifier: "AVERAGE", icon: 0, icon_expr: "0", name: "Averaged Value", description: "", condition: "" }, EnumItem { value: 2, value_expr: "DRIVER_TYPE_SUM", identifier: "SUM", icon: 0, icon_expr: "0", name: "Sum Values", description: "", condition: "" }, EnumItem { value: 1, value_expr: "DRIVER_TYPE_PYTHON", identifier: "SCRIPTED", icon: 0, icon_expr: "0", name: "Scripted Expression", description: "", condition: "" }, EnumItem { value: 3, value_expr: "DRIVER_TYPE_MIN", identifier: "MIN", icon: 0, icon_expr: "0", name: "Minimum Value", description: "", condition: "" }, EnumItem { value: 4, value_expr: "DRIVER_TYPE_MAX", identifier: "MAX", icon: 0, icon_expr: "0", name: "Maximum Value", description: "", condition: "" }] },
    EnumTable { name: "keyframe_flag_items", items: &[EnumItem { value: 16, value_expr: "INSERTKEY_REPLACE", identifier: "REPLACE", icon: 0, icon_expr: "0", name: "Replace", description: "Don't add any new keyframes, but just replace existing ones", condition: "" }, EnumItem { value: 1, value_expr: "INSERTKEY_NEEDED", identifier: "NEEDED", icon: 0, icon_expr: "0", name: "Needed", description: "Only adds keyframes that are needed", condition: "" }, EnumItem { value: 4, value_expr: "INSERTKEY_FAST", identifier: "FAST", icon: 0, icon_expr: "0", name: "Fast", description: "Fast keyframe insertion to avoid recalculating the curve each time", condition: "" }] },
    EnumTable { name: "prop_mode_extend_items", items: &[EnumItem { value: 0, value_expr: "FCURVE_EXTRAPOLATE_CONSTANT", identifier: "CONSTANT", icon: 0, icon_expr: "0", name: "Constant", description: "Hold values of endpoint keyframes", condition: "" }, EnumItem { value: 1, value_expr: "FCURVE_EXTRAPOLATE_LINEAR", identifier: "LINEAR", icon: 0, icon_expr: "0", name: "Linear", description: "Use slope of curve leading in/out of endpoint keyframes", condition: "" }] },
    EnumTable { name: "prop_mode_color_items", items: &[EnumItem { value: 0, value_expr: "FCURVE_COLOR_AUTO_RAINBOW", identifier: "AUTO_RAINBOW", icon: 0, icon_expr: "0", name: "Auto Rainbow", description: "Cycle through the rainbow, trying to give each curve a unique color", condition: "" }, EnumItem { value: 1, value_expr: "FCURVE_COLOR_AUTO_RGB", identifier: "AUTO_RGB", icon: 0, icon_expr: "0", name: "Auto XYZ to RGB", description: "Use axis colors for transform and color properties, and auto-rainbow for the rest", condition: "" }, EnumItem { value: 3, value_expr: "FCURVE_COLOR_AUTO_YRGB", identifier: "AUTO_YRGB", icon: 0, icon_expr: "0", name: "Auto WXYZ to YRGB", description: "Use WXYZ axis colors for quaternion/axis-angle rotations, XYZ axis colors for other transform and color properties, and auto-rainbow for the rest", condition: "" }, EnumItem { value: 2, value_expr: "FCURVE_COLOR_CUSTOM", identifier: "CUSTOM", icon: 0, icon_expr: "0", name: "User Defined", description: "Use custom hand-picked color for F-Curve", condition: "" }] },
];


// ---------------------------------------------------------------------------
// Local stand-in model for the DNA types this file exposes, plus the
// accessor / update / collection logic of the runtime half of the file.
// Pointer identity upstream becomes index or name identity here; depsgraph
// tagging and window-manager notifiers become returned `UpdateTags` values
// for the caller to apply, since no depsgraph exists in this crate yet.
// ---------------------------------------------------------------------------

use std::sync::atomic::{AtomicBool, Ordering};

pub const FMODIFIER_TYPE_NULL: i32 = 0;
pub const FMODIFIER_TYPE_GENERATOR: i32 = 1;
pub const FMODIFIER_TYPE_FN_GENERATOR: i32 = 2;
pub const FMODIFIER_TYPE_ENVELOPE: i32 = 3;
pub const FMODIFIER_TYPE_CYCLES: i32 = 4;
pub const FMODIFIER_TYPE_NOISE: i32 = 5;
pub const FMODIFIER_TYPE_LIMITS: i32 = 8;
pub const FMODIFIER_TYPE_STEPPED: i32 = 9;
pub const FMODIFIER_TYPE_SMOOTH: i32 = 10;

pub const FMODIFIER_FLAG_DISABLED: i32 = 1 << 0;
pub const FMODIFIER_FLAG_EXPANDED: i32 = 1 << 1;
pub const FMODIFIER_FLAG_ACTIVE: i32 = 1 << 2;
pub const FMODIFIER_FLAG_MUTED: i32 = 1 << 3;
pub const FMODIFIER_FLAG_RANGERESTRICT: i32 = 1 << 4;
pub const FMODIFIER_FLAG_USEINFLUENCE: i32 = 1 << 5;

pub const FCM_LIMIT_XMIN: i32 = 1 << 0;
pub const FCM_LIMIT_XMAX: i32 = 1 << 1;
pub const FCM_LIMIT_YMIN: i32 = 1 << 2;
pub const FCM_LIMIT_YMAX: i32 = 1 << 3;
pub const FCM_STEPPED_NO_BEFORE: i32 = 1 << 0;
pub const FCM_STEPPED_NO_AFTER: i32 = 1 << 1;
pub const FCM_GENERATOR_ADDITIVE: i32 = 1 << 0;

pub const DTAR_FLAG_ID_OB_ONLY: i32 = 1 << 1;
pub const DRIVER_FLAG_INVALID: i32 = 1 << 0;
pub const DRIVER_FLAG_RECOMPILE: i32 = 1 << 3;
pub const DRIVER_FLAG_RENAMEVAR: i32 = 1 << 4;
pub const MAX_DRIVER_TARGETS: usize = 8;
/// `MAKE_ID2('O', 'B')` from DNA_ID_enums.h.
pub const ID_OB: i32 = (b'B' as i32) << 8 | (b'O' as i32);
/// `MAKE_ID2('A', 'C')`.
pub const ID_AC: i32 = (b'C' as i32) << 8 | (b'A' as i32);
pub const MINAFRAMEF: f32 = -1_048_574.0;
pub const MAXFRAMEF: f32 = 1_048_574.0;
pub const UI_PANEL_DATA_EXPAND_ROOT: i32 = 1 << 0;

/// Side effects an update callback would have had upstream.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpdateTags {
    pub relations: bool,
    pub animation: bool,
    pub transform: bool,
    pub geometry: bool,
    pub notifier: &'static str,
}

/// Minimal ID reference: the two-letter type code plus the datablock name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdRef {
    pub idtype: i32,
    pub name: String,
    /// Set when the ID was made externally linked by `id_set`.
    pub lib_extern: bool,
}

impl IdRef {
    pub fn new(idtype: i32, name: &str) -> Self {
        Self { idtype, name: name.to_string(), lib_extern: false }
    }
}

/// `rna_FModifierType_refine`: concrete RNA struct for a modifier type.
pub fn fmodifier_refine(type_: i32) -> &'static str {
    match type_ {
        FMODIFIER_TYPE_GENERATOR => "FModifierGenerator",
        FMODIFIER_TYPE_FN_GENERATOR => "FModifierFunctionGenerator",
        FMODIFIER_TYPE_ENVELOPE => "FModifierEnvelope",
        FMODIFIER_TYPE_CYCLES => "FModifierCycles",
        FMODIFIER_TYPE_NOISE => "FModifierNoise",
        FMODIFIER_TYPE_LIMITS => "FModifierLimits",
        FMODIFIER_TYPE_STEPPED => "FModifierStepped",
        FMODIFIER_TYPE_SMOOTH => "FModifierSmooth",
        _ => "UnknownType",
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DriverTarget {
    pub id: Option<IdRef>,
    pub idtype: i32,
    pub flag: i32,
    pub rna_path: Option<String>,
    pub bone_target: String,
    pub transform_channel: i32,
    pub transform_space: i32,
    pub rotation_mode: i32,
    pub context_property: i32,
    pub fallback_value: f32,
}

impl DriverTarget {
    /// `rna_DriverTarget_id_set`. `can_use` stands in for the owner/target
    /// compatibility check and `linkable` for the ID-type linkability test.
    pub fn id_set(&mut self, value: Option<IdRef>, can_use: bool, linkable: bool) {
        let Some(mut id) = value else {
            self.id = None;
            return;
        };
        if !can_use {
            return;
        }
        if linkable {
            id.lib_extern = true;
        }
        self.id = Some(id);
    }

    /// `rna_DriverTarget_id_editable`: editable only once a type is chosen.
    pub fn id_editable(&self) -> bool {
        self.idtype != 0
    }

    /// `rna_DriverTarget_id_type_editable`.
    pub fn id_type_editable(&self) -> bool {
        self.flag & DTAR_FLAG_ID_OB_ONLY == 0
    }

    /// `rna_DriverTarget_id_type_set`: object-only targets stay objects, and
    /// an ID whose type no longer matches is cleared.
    pub fn id_type_set(&mut self, value: i32) {
        if self.flag & DTAR_FLAG_ID_OB_ONLY == 0 {
            self.idtype = value;
        } else {
            self.idtype = ID_OB;
        }
        if let Some(id) = &self.id {
            if id.idtype != self.idtype {
                self.id = None;
            }
        }
    }

    pub fn rna_path_get(&self) -> &str {
        self.rna_path.as_deref().unwrap_or("")
    }

    pub fn rna_path_length(&self) -> usize {
        self.rna_path.as_deref().map_or(0, str::len)
    }

    /// Empty input clears the path, matching the upstream setter.
    pub fn rna_path_set(&mut self, value: &str) {
        self.rna_path = if value.is_empty() { None } else { Some(value.to_string()) };
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DriverVar {
    pub name: String,
    pub type_: i32,
    pub flag: i32,
    pub num_targets: i32,
    /// Always `MAX_DRIVER_TARGETS` slots, as upstream.
    pub targets: Vec<DriverTarget>,
}

impl Default for DriverVar {
    fn default() -> Self {
        Self {
            name: String::new(),
            type_: 0,
            flag: 0,
            num_targets: 0,
            targets: vec![DriverTarget::default(); MAX_DRIVER_TARGETS],
        }
    }
}

/// Characters that make a driver variable name invalid, mirroring the
/// validation the name setter triggers.
pub fn driver_variable_name_is_valid(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let first = name.chars().next().unwrap();
    if first.is_ascii_digit() || first == '_' {
        return false;
    }
    !name.chars().any(|c| {
        matches!(
            c,
            '~' | '`'
                | '!'
                | '@'
                | '#'
                | '$'
                | '%'
                | '^'
                | '&'
                | '*'
                | '+'
                | '='
                | '-'
                | '/'
                | '\\'
                | '?'
                | ':'
                | ';'
                | '<'
                | '>'
                | '{'
                | '}'
                | '['
                | ']'
                | '|'
                | ' '
                | '.'
                | '\t'
                | '\n'
                | '\r'
        )
    })
}

impl DriverVar {
    /// `rna_DriverVariable_type_set` records the type; rebuilding the target
    /// slots for the new type needs the driver runtime (see STATUS).
    pub fn type_set(&mut self, value: i32) {
        self.type_ = value;
    }

    /// `rna_DriverVariable_name_set`, with uniqueness resolved against the
    /// sibling names the caller supplies (upstream walks the driver list).
    pub fn name_set(&mut self, value: &str, siblings: &[String]) {
        self.name = value.to_string();
        if !driver_variable_name_is_valid(&self.name) {
            // Upstream only flags invalid names; it does not rewrite them.
            self.flag |= 1;
        } else {
            self.flag &= !1;
        }
        if siblings.iter().any(|sibling| sibling == &self.name) {
            for suffix in 1..1000 {
                let candidate = format!("{}.{:03}", self.name, suffix);
                if !siblings.iter().any(|sibling| sibling == &candidate) {
                    self.name = candidate;
                    break;
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChannelDriver {
    pub flag: i32,
    pub type_: i32,
    pub expression: String,
    pub variables: Vec<DriverVar>,
    pub use_self: bool,
}

impl ChannelDriver {
    /// `rna_ChannelDriver_is_simple_expression_get`, approximated locally:
    /// a bare identifier or numeric literal needs no expression compile.
    /// The authoritative test lives in the driver runtime (see STATUS).
    pub fn is_simple_expression(&self) -> bool {
        let expr = self.expression.trim();
        if expr.is_empty() {
            return false;
        }
        if expr.parse::<f64>().is_ok() {
            return true;
        }
        let mut chars = expr.chars();
        let first = chars.next().unwrap();
        (first.is_alphabetic() || first == '_')
            && chars.all(|c| c.is_alphanumeric() || c == '_')
    }

    /// `rna_ChannelDriver_update_data_impl`.
    pub fn update_data(&mut self) -> UpdateTags {
        self.flag &= !DRIVER_FLAG_INVALID;
        UpdateTags {
            relations: true,
            transform: true,
            geometry: true,
            notifier: "NC_SCENE|ND_FRAME",
            ..UpdateTags::default()
        }
    }

    /// `rna_ChannelDriver_update_expr`: mark for recompile, then update.
    pub fn update_expr(&mut self) -> UpdateTags {
        self.flag |= DRIVER_FLAG_INVALID | DRIVER_FLAG_RECOMPILE;
        let tags = self.update_data();
        // update_data clears INVALID again upstream; RECOMPILE stays until
        // the expression is actually recompiled by the driver runtime.
        tags
    }

    /// `rna_DriverVariable_update_name` side effects.
    pub fn variable_renamed(&mut self) -> UpdateTags {
        self.flag |= DRIVER_FLAG_RENAMEVAR;
        self.update_data()
    }

    /// `rna_Driver_new_variable`.
    pub fn new_variable(&mut self) -> usize {
        self.variables.push(DriverVar::default());
        self.variables.len() - 1
    }

    /// `rna_Driver_remove_variable`.
    pub fn remove_variable(&mut self, index: usize) -> Result<(), String> {
        if index >= self.variables.len() {
            return Err("Variable does not exist in this driver".to_string());
        }
        self.variables.remove(index);
        Ok(())
    }
}

/// One keyframe: handle, control point and handle as (frame, value) pairs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 2]; 3],
    pub handle1_type: i32,
    pub handle2_type: i32,
    pub interpolation: i32,
    pub easing: i32,
    pub keyframe_type: i32,
    pub flag: i32,
    pub back: f32,
    pub amplitude: f32,
    pub period: f32,
}

impl Default for BezTriple {
    fn default() -> Self {
        Self {
            vec: [[0.0; 2]; 3],
            handle1_type: 0,
            handle2_type: 0,
            interpolation: 0,
            easing: 0,
            keyframe_type: 0,
            flag: 0,
            back: 0.0,
            amplitude: 0.0,
            period: 0.0,
        }
    }
}

impl BezTriple {
    pub fn new(frame: f32, value: f32) -> Self {
        Self { vec: [[frame, value], [frame, value], [frame, value]], ..Self::default() }
    }
    pub fn handle1_get(&self) -> [f32; 2] {
        self.vec[0]
    }
    pub fn handle1_set(&mut self, values: [f32; 2]) {
        self.vec[0] = values;
    }
    pub fn handle2_get(&self) -> [f32; 2] {
        self.vec[2]
    }
    pub fn handle2_set(&mut self, values: [f32; 2]) {
        self.vec[2] = values;
    }
    pub fn ctrlpoint_get(&self) -> [f32; 2] {
        self.vec[1]
    }
    pub fn ctrlpoint_set(&mut self, values: [f32; 2]) {
        self.vec[1] = values;
    }
    /// UI setter: handles travel with the control point by the same delta.
    pub fn ctrlpoint_ui_set(&mut self, values: [f32; 2]) {
        let frame_delta = values[0] - self.vec[1][0];
        let value_delta = values[1] - self.vec[1][1];
        self.vec[0][0] += frame_delta;
        self.vec[0][1] += value_delta;
        self.vec[1] = values;
        self.vec[2][0] += frame_delta;
        self.vec[2][1] += value_delta;
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EnvelopePoint {
    pub min: f32,
    pub max: f32,
    pub time: f32,
    pub f1: f32,
    pub f2: f32,
}

/// Type-specific F-Modifier payloads (the SDNA `data` of each subtype).
#[derive(Debug, Clone, PartialEq)]
pub enum FModifierData {
    Generator { flag: i32, mode: i32, poly_order: i32, coefficients: Vec<f32> },
    FunctionGenerator {
        flag: i32,
        type_: i32,
        amplitude: f32,
        phase_multiplier: f32,
        phase_offset: f32,
        value_offset: f32,
    },
    Envelope { points: Vec<EnvelopePoint>, reference_value: f32, default_min: f32, default_max: f32 },
    Cycles {
        before_mode: i32,
        before_cycles: i32,
        after_mode: i32,
        after_cycles: i32,
        influence: f32,
    },
    Noise {
        offset: f32,
        phase: f32,
        scale: f32,
        strength: f32,
        depth: i32,
        modification: i32,
    },
    Limits { flag: i32, xmin: f32, xmax: f32, ymin: f32, ymax: f32 },
    Stepped { flag: i32, step_size: f32, offset: f32, start_frame: f32, end_frame: f32 },
    Smooth { width: f32, iterations: i32 },
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FModifier {
    pub name: String,
    pub type_: i32,
    pub flag: i32,
    pub influence: f32,
    pub sfra: f32,
    pub efra: f32,
    pub blendin: f32,
    pub blendout: f32,
    pub ui_expand_flag: i32,
    pub data: FModifierData,
}

impl FModifier {
    pub fn new(type_: i32) -> Self {
        let data = match type_ {
            FMODIFIER_TYPE_GENERATOR => FModifierData::Generator {
                flag: 0,
                mode: 0,
                poly_order: 1,
                coefficients: vec![0.0, 0.0],
            },
            FMODIFIER_TYPE_FN_GENERATOR => FModifierData::FunctionGenerator {
                flag: 0,
                type_: 0,
                amplitude: 1.0,
                phase_multiplier: 1.0,
                phase_offset: 0.0,
                value_offset: 0.0,
            },
            FMODIFIER_TYPE_ENVELOPE => FModifierData::Envelope {
                points: Vec::new(),
                reference_value: 0.0,
                default_min: -1.0,
                default_max: 1.0,
            },
            FMODIFIER_TYPE_CYCLES => FModifierData::Cycles {
                before_mode: 0,
                before_cycles: 0,
                after_mode: 0,
                after_cycles: 0,
                influence: 1.0,
            },
            FMODIFIER_TYPE_NOISE => FModifierData::Noise {
                offset: 0.0,
                phase: 0.0,
                scale: 1.0,
                strength: 1.0,
                depth: 0,
                modification: 0,
            },
            FMODIFIER_TYPE_LIMITS => {
                FModifierData::Limits { flag: 0, xmin: 0.0, xmax: 0.0, ymin: 0.0, ymax: 0.0 }
            }
            FMODIFIER_TYPE_STEPPED => FModifierData::Stepped {
                flag: 0,
                step_size: 1.0,
                offset: 0.0,
                start_frame: 0.0,
                end_frame: 0.0,
            },
            FMODIFIER_TYPE_SMOOTH => FModifierData::Smooth { width: 1.0, iterations: 1 },
            _ => FModifierData::None,
        };
        Self {
            name: fmodifier_refine(type_).to_string(),
            type_,
            flag: 0,
            influence: 1.0,
            sfra: 0.0,
            efra: 0.0,
            blendin: 0.0,
            blendout: 0.0,
            ui_expand_flag: 0,
            data,
        }
    }

    /// `rna_FModifier_active_set`: always switches on, never toggles.
    pub fn active_set(&mut self) {
        self.flag |= FMODIFIER_FLAG_ACTIVE;
    }
    pub fn is_active(&self) -> bool {
        self.flag & FMODIFIER_FLAG_ACTIVE != 0
    }

    /// Start frame setter keeps `sfra <= efra` by pushing the end out.
    pub fn start_frame_set(&mut self, value: f32) {
        self.sfra = value.clamp(MINAFRAMEF, MAXFRAMEF);
        self.efra = self.efra.max(self.sfra);
    }
    pub fn end_frame_set(&mut self, value: f32) {
        self.efra = value.clamp(MINAFRAMEF, MAXFRAMEF);
        self.sfra = self.sfra.min(self.efra);
    }
    pub fn start_frame_range(&self) -> (f32, f32, f32, f32) {
        (MINAFRAMEF, MAXFRAMEF, MINAFRAMEF, MAXFRAMEF)
    }
    pub fn end_frame_range(&self) -> (f32, f32, f32, f32) {
        let softmin = if self.flag & FMODIFIER_FLAG_RANGERESTRICT != 0 {
            self.sfra
        } else {
            MINAFRAMEF
        };
        (MINAFRAMEF, MAXFRAMEF, softmin, MAXFRAMEF)
    }
    /// Blending can span at most the restricted range.
    pub fn blending_range(&self) -> (f32, f32) {
        (0.0, self.efra - self.sfra)
    }

    pub fn name_set(&mut self, value: &str) {
        self.name = value.to_string();
    }

    /// `rna_FModifier_show_expanded_set`.
    pub fn show_expanded_set(&mut self, value: bool) {
        if value {
            self.ui_expand_flag |= UI_PANEL_DATA_EXPAND_ROOT;
        } else {
            self.ui_expand_flag &= !UI_PANEL_DATA_EXPAND_ROOT;
        }
    }

    pub fn coefficients_length(&self) -> usize {
        match &self.data {
            FModifierData::Generator { coefficients, .. } => coefficients.len(),
            _ => 0,
        }
    }
    pub fn coefficients_get(&self) -> Vec<f32> {
        match &self.data {
            FModifierData::Generator { coefficients, .. } => coefficients.clone(),
            _ => Vec::new(),
        }
    }
    /// Copies at most the existing array size, as the upstream memcpy does.
    pub fn coefficients_set(&mut self, values: &[f32]) {
        if let FModifierData::Generator { coefficients, .. } = &mut self.data {
            for (dst, src) in coefficients.iter_mut().zip(values.iter()) {
                *dst = *src;
            }
        }
    }

    // Limits setters keep each min/max pair ordered.
    pub fn limits_minx_set(&mut self, value: f32) {
        if let FModifierData::Limits { xmin, xmax, .. } = &mut self.data {
            *xmin = value;
            *xmax = xmax.max(*xmin);
        }
    }
    pub fn limits_maxx_set(&mut self, value: f32) {
        if let FModifierData::Limits { xmin, xmax, .. } = &mut self.data {
            *xmax = value;
            *xmin = xmin.min(*xmax);
        }
    }
    pub fn limits_miny_set(&mut self, value: f32) {
        if let FModifierData::Limits { ymin, ymax, .. } = &mut self.data {
            *ymin = value;
            *ymax = ymax.max(*ymin);
        }
    }
    pub fn limits_maxy_set(&mut self, value: f32) {
        if let FModifierData::Limits { ymin, ymax, .. } = &mut self.data {
            *ymax = value;
            *ymin = ymin.min(*ymax);
        }
    }
    pub fn limits_maxx_range(&self) -> (f32, f32, f32, f32) {
        let softmin = match &self.data {
            FModifierData::Limits { flag, xmin, .. } if flag & FCM_LIMIT_XMIN != 0 => *xmin,
            _ => MINAFRAMEF,
        };
        (MINAFRAMEF, MAXFRAMEF, softmin, MAXFRAMEF)
    }
    pub fn limits_maxy_range(&self) -> (f32, f32, f32, f32) {
        let softmin = match &self.data {
            FModifierData::Limits { flag, ymin, .. } if flag & FCM_LIMIT_YMIN != 0 => *ymin,
            _ => f32::MIN,
        };
        (f32::MIN, f32::MAX, softmin, f32::MAX)
    }

    pub fn stepped_start_frame_range(&self) -> (f32, f32) {
        let max = match &self.data {
            FModifierData::Stepped { flag, end_frame, .. } if flag & FCM_STEPPED_NO_AFTER != 0 => {
                *end_frame
            }
            _ => MAXFRAMEF,
        };
        (MINAFRAMEF, max)
    }
    pub fn stepped_end_frame_range(&self) -> (f32, f32) {
        let min = match &self.data {
            FModifierData::Stepped { flag, start_frame, .. }
                if flag & FCM_STEPPED_NO_BEFORE != 0 =>
            {
                *start_frame
            }
            _ => MINAFRAMEF,
        };
        (min, MAXFRAMEF)
    }
    /// Stepped start/end mirror onto the base modifier range as well.
    pub fn stepped_frame_start_set(&mut self, value: f32) {
        let (lo, hi) = self.stepped_start_frame_range();
        let value = value.clamp(lo, hi);
        if let FModifierData::Stepped { start_frame, .. } = &mut self.data {
            *start_frame = value;
        }
        self.sfra = value;
    }
    pub fn stepped_frame_end_set(&mut self, value: f32) {
        let (lo, hi) = self.stepped_end_frame_range();
        let value = value.clamp(lo, hi);
        if let FModifierData::Stepped { end_frame, .. } = &mut self.data {
            *end_frame = value;
        }
        self.efra = value;
    }

    /// `rna_FModifierEnvelope_points_add`: sorted insert, duplicates refused.
    pub fn envelope_points_add(&mut self, frame: f32) -> Result<usize, String> {
        let FModifierData::Envelope { points, .. } = &mut self.data else {
            return Err("Not an envelope F-Modifier".to_string());
        };
        if points.iter().any(|point| point.time == frame) {
            return Err(format!("Already a control point at frame {frame:.6}"));
        }
        let index = points.partition_point(|point| point.time < frame);
        points.insert(
            index,
            EnvelopePoint { min: -1.0, max: 1.0, time: frame, f1: 0.0, f2: 0.0 },
        );
        Ok(index)
    }

    pub fn envelope_points_remove(&mut self, index: usize) -> Result<(), String> {
        let FModifierData::Envelope { points, .. } = &mut self.data else {
            return Err("Not an envelope F-Modifier".to_string());
        };
        if index >= points.len() {
            return Err("Control point not in Envelope F-Modifier".to_string());
        }
        points.remove(index);
        Ok(())
    }
}

/// `rna_FModifier_active_update`: activating one clears the others.
pub fn fmodifier_active_update(modifiers: &mut [FModifier], active: usize) {
    for (index, modifier) in modifiers.iter_mut().enumerate() {
        if index == active {
            modifier.flag |= FMODIFIER_FLAG_ACTIVE;
        } else {
            modifier.flag &= !FMODIFIER_FLAG_ACTIVE;
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub flag: i32,
    pub extrapolation: i32,
    pub color_mode: i32,
    pub color: [f32; 3],
    pub keyframes: Vec<BezTriple>,
    pub samples: Vec<[f32; 2]>,
    pub modifiers: Vec<FModifier>,
    pub driver: Option<ChannelDriver>,
    pub group_name: Option<String>,
}

static IS_VALID_WARNED: AtomicBool = AtomicBool::new(false);

impl FCurve {
    pub fn rna_path_get(&self) -> &str {
        &self.rna_path
    }
    pub fn rna_path_length(&self) -> usize {
        self.rna_path.len()
    }
    pub fn rna_path_set(&mut self, value: &str) {
        self.rna_path = value.to_string();
    }

    /// RNA path of a curve inside an action channelbag, when known.
    pub fn path_in_channelbag(channelbag_path: &str, index: usize) -> String {
        format!("{channelbag_path}.fcurves[{index}]")
    }

    /// `rna_FCurve_group_set` validation, with ID identity by name.
    pub fn group_set(
        &mut self,
        owner_id: Option<&IdRef>,
        group_owner_id: Option<&IdRef>,
        group_name: Option<&str>,
        same_channelbag: bool,
    ) -> Result<(), String> {
        let (Some(owner), Some(group_owner)) = (owner_id, group_owner_id) else {
            return Err("one of the ID's for the groups to assign to is invalid".to_string());
        };
        if owner != group_owner {
            return Err("IDs differ".to_string());
        }
        if self.group_name.as_deref() == group_name {
            return Err("F-Curve already belongs to this group".to_string());
        }
        if !same_channelbag {
            return Err(format!(
                "F-Curve (datapath: '{}') doesn't belong to the same channel bag as channel group '{}'",
                self.rna_path,
                group_name.unwrap_or("")
            ));
        }
        self.group_name = group_name.map(str::to_string);
        Ok(())
    }

    /// Time extents from keyframes (samples when there are no keyframes).
    pub fn range(&self) -> [f32; 2] {
        let mut times = self.keyframes.iter().map(|key| key.vec[1][0]);
        match times.next() {
            None => {
                let mut sample_times = self.samples.iter().map(|sample| sample[0]);
                match sample_times.next() {
                    None => [0.0, 0.0],
                    Some(first) => {
                        let (mut lo, mut hi) = (first, first);
                        for time in sample_times {
                            lo = lo.min(time);
                            hi = hi.max(time);
                        }
                        [lo, hi]
                    }
                }
            }
            Some(first) => {
                let (mut lo, mut hi) = (first, first);
                for time in times {
                    lo = lo.min(time);
                    hi = hi.max(time);
                }
                [lo, hi]
            }
        }
    }

    /// Deprecated compatibility property: always true, warns once.
    pub fn is_valid_get() -> bool {
        IS_VALID_WARNED.store(true, Ordering::Relaxed);
        true
    }
    pub fn is_valid_set(_value: bool) {
        IS_VALID_WARNED.store(true, Ordering::Relaxed);
    }
    pub fn is_valid_warning_shown() -> bool {
        IS_VALID_WARNED.load(Ordering::Relaxed)
    }

    pub fn is_empty(&self) -> bool {
        self.keyframes.is_empty() && self.samples.is_empty()
    }

    pub fn sort(&mut self) {
        self.keyframes
            .sort_by(|a, b| a.vec[1][0].partial_cmp(&b.vec[1][0]).unwrap_or(std::cmp::Ordering::Equal));
    }

    /// Remove later keys sharing a frame with an earlier key (sorted input).
    pub fn deduplicate(&mut self) {
        self.keyframes.dedup_by(|later, earlier| later.vec[1][0] == earlier.vec[1][0]);
    }

    /// Simplified handle recalculation: handles may not cross neighbouring
    /// keyframes or their own control point in time. Full auto-clamped /
    /// auto handle solving needs the animation runtime (see STATUS).
    pub fn handles_recalc(&mut self) {
        let count = self.keyframes.len();
        for index in 0..count {
            let frame = self.keyframes[index].vec[1][0];
            let prev_frame = if index > 0 { self.keyframes[index - 1].vec[1][0] } else { frame };
            let next_frame =
                if index + 1 < count { self.keyframes[index + 1].vec[1][0] } else { frame };
            let key = &mut self.keyframes[index];
            key.vec[0][0] = key.vec[0][0].clamp(prev_frame, frame);
            key.vec[2][0] = key.vec[2][0].clamp(frame, next_frame);
        }
    }

    /// Sort, deduplicate and recalculate handles, then tag animation.
    pub fn update_data(&mut self) -> UpdateTags {
        self.sort();
        self.deduplicate();
        self.handles_recalc();
        UpdateTags { animation: true, ..UpdateTags::default() }
    }

    pub fn active_modifier_index(&self) -> Option<usize> {
        self.modifiers.iter().position(|modifier| modifier.is_active())
    }
    pub fn active_modifier_set(&mut self, index: Option<usize>) {
        for (position, modifier) in self.modifiers.iter_mut().enumerate() {
            if Some(position) == index {
                modifier.flag |= FMODIFIER_FLAG_ACTIVE;
            } else {
                modifier.flag &= !FMODIFIER_FLAG_ACTIVE;
            }
        }
    }

    pub fn modifiers_new(&mut self, type_: i32) -> usize {
        self.modifiers.push(FModifier::new(type_));
        self.modifiers.len() - 1
    }
    pub fn modifiers_remove(&mut self, index: usize) -> Result<UpdateTags, String> {
        if index >= self.modifiers.len() {
            return Err("F-Curve modifier not found in F-Curve".to_string());
        }
        self.modifiers.remove(index);
        Ok(UpdateTags { animation: true, ..UpdateTags::default() })
    }

    /// Insert (or replace at the same frame) a keyframe; returns its index.
    pub fn keyframe_points_insert(
        &mut self,
        frame: f32,
        value: f32,
        keyframe_type: i32,
    ) -> usize {
        let index = self.keyframes.partition_point(|key| key.vec[1][0] < frame);
        if index < self.keyframes.len() && self.keyframes[index].vec[1][0] == frame {
            self.keyframes[index].vec[1][1] = value;
            self.keyframes[index].keyframe_type = keyframe_type;
            return index;
        }
        let mut key = BezTriple::new(frame, value);
        key.keyframe_type = keyframe_type;
        self.keyframes.insert(index, key);
        index
    }

    /// Append `count` default keyframe points (non-positive counts ignored).
    pub fn keyframe_points_add(&mut self, count: i32) {
        if count <= 0 {
            return;
        }
        for _ in 0..count {
            self.keyframes.push(BezTriple::default());
        }
    }

    pub fn keyframe_points_remove(
        &mut self,
        index: usize,
        fast: bool,
    ) -> Result<UpdateTags, String> {
        if index >= self.keyframes.len() {
            return Err("Keyframe not in F-Curve".to_string());
        }
        self.keyframes.remove(index);
        if !fast {
            self.handles_recalc();
        }
        Ok(UpdateTags { animation: true, ..UpdateTags::default() })
    }

    pub fn keyframe_points_clear(&mut self) -> UpdateTags {
        self.keyframes.clear();
        UpdateTags { animation: true, ..UpdateTags::default() }
    }

    /// Piecewise-linear evaluation over keyframes. Bezier interpolation,
    /// extrapolation modes and F-Modifier stacking need the animation
    /// runtime and are named in STATUS; this is the local stand-in.
    pub fn evaluate(&self, frame: f32) -> f32 {
        if self.keyframes.is_empty() {
            return 0.0;
        }
        if frame <= self.keyframes[0].vec[1][0] {
            return self.keyframes[0].vec[1][1];
        }
        let last = self.keyframes[self.keyframes.len() - 1];
        if frame >= last.vec[1][0] {
            return last.vec[1][1];
        }
        let index = self.keyframes.partition_point(|key| key.vec[1][0] < frame);
        let (a, b) = (self.keyframes[index - 1], self.keyframes[index]);
        let span = b.vec[1][0] - a.vec[1][0];
        if span == 0.0 {
            return b.vec[1][1];
        }
        let factor = (frame - a.vec[1][0]) / span;
        a.vec[1][1] + factor * (b.vec[1][1] - a.vec[1][1])
    }
}

/// `rna_FCurve_find_driver_by_variable`: index of the driver curve owning
/// the variable at `variable_index` of one of the curves, by identity of
/// the (curve, variable) pair the caller resolved.
pub fn find_driver_by_variable(
    curves: &[FCurve],
    owner_curve: usize,
    variable_index: usize,
) -> Option<usize> {
    let driver = curves.get(owner_curve)?.driver.as_ref()?;
    if variable_index < driver.variables.len() {
        Some(owner_curve)
    } else {
        None
    }
}

/// `rna_FCurve_find_driver_by_target`: searches every target slot of every
/// variable (all `MAX_DRIVER_TARGETS`, not just the active count).
pub fn find_driver_by_target(
    curves: &[FCurve],
    target_id_name: &str,
    target_rna_path: &str,
) -> Option<usize> {
    curves.iter().position(|curve| {
        curve.driver.as_ref().is_some_and(|driver| {
            driver.variables.iter().any(|variable| {
                variable.targets.iter().any(|target| {
                    target.id.as_ref().is_some_and(|id| id.name == target_id_name)
                        && target.rna_path_get() == target_rna_path
                })
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_tables_are_populated() {
        assert_eq!(STRUCTS.len(), 20);
        assert!(property("FCurve", "keyframe_points").is_some());
        assert!(property("FModifierGenerator", "poly_order").is_some());
        assert_eq!(property("FModifierGenerator", "poly_order").unwrap().range, "1, 100");
        assert!(function_def("FCurveKeyframePoints", "insert").is_some());
        let table = enum_table("generator_mode_items").unwrap();
        assert_eq!(table.by_identifier("POLYNOMIAL").unwrap().value, 0);
        assert_eq!(table.by_identifier("POLYNOMIAL_FACTORISED").unwrap().value, 1);
    }

    #[test]
    fn refine_maps_modifier_types() {
        assert_eq!(fmodifier_refine(FMODIFIER_TYPE_NOISE), "FModifierNoise");
        assert_eq!(fmodifier_refine(999), "UnknownType");
    }

    #[test]
    fn driver_target_id_type_rules() {
        let mut target = DriverTarget::default();
        assert!(!target.id_editable());
        target.id_type_set(ID_OB);
        assert!(target.id_editable());
        target.id_set(Some(IdRef::new(ID_OB, "Cube")), true, true);
        assert!(target.id.as_ref().unwrap().lib_extern);
        target.id_type_set(1234);
        assert!(target.id.is_none());
        target.flag |= DTAR_FLAG_ID_OB_ONLY;
        target.id_type_set(1234);
        assert_eq!(target.idtype, ID_OB);
        target.rna_path_set("location[0]");
        assert_eq!(target.rna_path_length(), 11);
        target.rna_path_set("");
        assert_eq!(target.rna_path_get(), "");
    }

    #[test]
    fn keyframe_ctrlpoint_ui_moves_handles() {
        let mut key = BezTriple { vec: [[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]], ..BezTriple::default() };
        key.ctrlpoint_ui_set([3.0, 4.0]);
        assert_eq!(key.handle1_get(), [2.0, 3.0]);
        assert_eq!(key.ctrlpoint_get(), [3.0, 4.0]);
        assert_eq!(key.handle2_get(), [4.0, 5.0]);
    }

    #[test]
    fn modifier_frame_and_limits_ordering() {
        let mut modifier = FModifier::new(FMODIFIER_TYPE_LIMITS);
        modifier.start_frame_set(10.0);
        assert_eq!(modifier.efra, 10.0);
        modifier.end_frame_set(5.0);
        assert_eq!(modifier.sfra, 5.0);
        modifier.limits_minx_set(3.0);
        modifier.limits_maxx_set(1.0);
        match modifier.data {
            FModifierData::Limits { xmin, xmax, .. } => assert_eq!((xmin, xmax), (1.0, 1.0)),
            _ => panic!("limits data expected"),
        }
    }

    #[test]
    fn envelope_points_sorted_and_unique() {
        let mut modifier = FModifier::new(FMODIFIER_TYPE_ENVELOPE);
        assert_eq!(modifier.envelope_points_add(10.0).unwrap(), 0);
        assert_eq!(modifier.envelope_points_add(5.0).unwrap(), 0);
        assert!(modifier.envelope_points_add(5.0).is_err());
        assert!(modifier.envelope_points_remove(9).is_err());
        modifier.envelope_points_remove(0).unwrap();
    }

    #[test]
    fn fcurve_insert_evaluate_range() {
        let mut curve = FCurve::default();
        curve.keyframe_points_insert(1.0, 0.0, 0);
        curve.keyframe_points_insert(11.0, 10.0, 0);
        curve.keyframe_points_insert(11.0, 20.0, 0);
        assert_eq!(curve.keyframes.len(), 2);
        assert_eq!(curve.evaluate(6.0), 10.0);
        assert_eq!(curve.range(), [1.0, 11.0]);
        assert!(!curve.is_empty());
        assert!(FCurve::is_valid_get());
    }

    #[test]
    fn driver_variables_and_simple_expression() {
        let mut driver = ChannelDriver { expression: "var".to_string(), ..ChannelDriver::default() };
        assert!(driver.is_simple_expression());
        driver.expression = "var + 1".to_string();
        assert!(!driver.is_simple_expression());
        let index = driver.new_variable();
        assert_eq!(index, 0);
        assert!(driver.remove_variable(5).is_err());
        driver.remove_variable(0).unwrap();
        assert!(driver_variable_name_is_valid("speed"));
        assert!(!driver_variable_name_is_valid("1speed"));
        assert!(!driver_variable_name_is_valid("my var"));
    }
}
