// Rust port of upstream Blender file `source/blender/makesrna/intern/rna_wm_gizmo_api.cc`.
//
// Gizmo API functions: preset box/arrow/circle drawing and target property/operator binding with its validation rules.
//
// Upstream commit: 7d892b4e. Write-only conversion phase: this file is
// self-contained, neighbouring types are duplicated locally, and module
// wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_wm_gizmo_api.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 310;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: preset-shape drawing (ED_gizmo_draw_preset_*) and bound-pointer validity checks belong to the gizmo library/RNA runtime; draw requests and target validation modelled over stand-ins";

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
];

pub static PROPERTY_DEFS: &[PropertyDef] = &[
];

pub static FUNCTION_DEFS: &[FunctionDef] = &[
    FunctionDef { struct_name: "Gizmo", identifier: "draw_preset_box", callback: "rna_gizmo_draw_preset_box", description: "Draw a box", flags: &[], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "matrix", kind: "float_array", extra_args: "{4, 4}, PROP_MATRIX", label: "", description: "The matrix to transform", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "select_id", kind: "int", extra_args: "", label: "ID to use when gizmo is selectable. Use -1 when not selecting.", description: "", sdna: None, range: Some(("-1", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: Some("-1"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "draw_preset_arrow", callback: "rna_gizmo_draw_preset_arrow", description: "Draw a box", flags: &[], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "matrix", kind: "float_array", extra_args: "{4, 4}, PROP_MATRIX", label: "", description: "The matrix to transform", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "axis", kind: "enum", extra_args: "", label: "", description: "Arrow Orientation", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("2"), enum_items: Some("rna_enum_object_axis_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Gizmo", identifier: "select_id", kind: "int", extra_args: "", label: "ID to use when gizmo is selectable. Use -1 when not selecting.", description: "", sdna: None, range: Some(("-1", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: Some("-1"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "draw_preset_circle", callback: "rna_gizmo_draw_preset_circle", description: "Draw a box", flags: &[], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "matrix", kind: "float_array", extra_args: "{4, 4}, PROP_MATRIX", label: "", description: "The matrix to transform", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "axis", kind: "enum", extra_args: "", label: "", description: "Arrow Orientation", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: Some("2"), enum_items: Some("rna_enum_object_axis_items"), funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Gizmo", identifier: "select_id", kind: "int", extra_args: "", label: "ID to use when gizmo is selectable. Use -1 when not selecting.", description: "", sdna: None, range: Some(("-1", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: Some("-1"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "target_set_prop", callback: "rna_gizmo_target_set_prop", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "target", kind: "string", extra_args: "", label: "", description: "Target property", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "data", kind: "pointer", extra_args: "", label: "", description: "Data from which to take property", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("AnyType"), flags: &["never_null", "required", "rna_pointer"] },
        PropertyDef { struct_name: "Gizmo", identifier: "property", kind: "string", extra_args: "", label: "", description: "Identifier of property in data", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "index", kind: "int", extra_args: "", label: "", description: "", sdna: None, range: Some(("-1", "INT_MAX")), soft_range: None, step: None, precision: None, default_value: Some("-1"), enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "target_set_operator", callback: "rna_gizmo_target_set_operator", description: "Operator to run when activating the gizmo (overrides property targets)", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "operator", kind: "string", extra_args: "", label: "", description: "Target operator", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "index", kind: "int", extra_args: "", label: "Part index", description: "", sdna: None, range: Some(("0", "255")), soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &[] },
        PropertyDef { struct_name: "Gizmo", identifier: "properties", kind: "pointer", extra_args: "", label: "", description: "Operator properties to fill in", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: Some("OperatorProperties"), flags: &["never_null", "required", "rna_pointer", "function_return"] },
    ] },
    FunctionDef { struct_name: "Gizmo", identifier: "target_is_valid", callback: "rna_gizmo_target_is_valid", description: "", flags: &["use_reports"], parameters: &[
        PropertyDef { struct_name: "Gizmo", identifier: "property", kind: "string", extra_args: "", label: "", description: "Property identifier", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["required"] },
        PropertyDef { struct_name: "Gizmo", identifier: "result", kind: "bool", extra_args: "", label: "", description: "", sdna: None, range: None, soft_range: None, step: None, precision: None, default_value: None, enum_items: None, funcs: &[], update: None, struct_type: None, flags: &["function_return"] },
    ] },
];

// ---------------------------------------------------------------------------
// Runtime behaviour: preset drawing requests and gizmo target properties,
// over local stand-ins. Actual drawing belongs to the gizmo library.
// ---------------------------------------------------------------------------

/// Property data kinds a gizmo target can bind to. Values follow the RNA
/// property-type enum order used in the mismatch report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyType {
    Boolean,
    Int,
    Float,
    String,
    Enum,
    Pointer,
    Collection,
}

impl PropertyType {
    pub fn identifier(&self) -> &'static str {
        match self {
            PropertyType::Boolean => "BOOLEAN",
            PropertyType::Int => "INT",
            PropertyType::Float => "FLOAT",
            PropertyType::String => "STRING",
            PropertyType::Enum => "ENUM",
            PropertyType::Pointer => "POINTER",
            PropertyType::Collection => "COLLECTION",
        }
    }
}

/// A declared target property of a gizmo type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GizmoPropertyType {
    pub name: String,
    pub data_type: PropertyType,
    pub array_length: i32,
}

/// A bound target: which RNA property (and optional array index) drives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GizmoTargetBinding {
    pub target: String,
    pub data_struct: String,
    pub property: String,
    pub index: i32,
}

/// Operator binding for one gizmo part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GizmoOperatorBinding {
    pub part_index: i32,
    pub operator: String,
    /// Property group created for the operator, named after the gizmo
    /// properties group upstream.
    pub properties_group: String,
}

/// One preset-shape draw request recorded by the draw callbacks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DrawPreset {
    Box { matrix: [f32; 16], select_id: i32 },
    Arrow { matrix: [f32; 16], axis: i32, select_id: i32 },
    Circle { matrix: [f32; 16], axis: i32, select_id: i32 },
}

/// Local stand-in for a gizmo instance plus its type's target declarations.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Gizmo {
    pub type_idname: String,
    pub target_types: Vec<GizmoPropertyType>,
    pub bindings: Vec<GizmoTargetBinding>,
    pub operator_bindings: Vec<GizmoOperatorBinding>,
    pub draw_requests: Vec<DrawPreset>,
    /// Targets whose bound property is currently valid, by name. The real
    /// validity check inspects the bound RNA pointer.
    pub valid_targets: Vec<String>,
}

impl Gizmo {
    pub fn draw_preset_box(&mut self, matrix: [f32; 16], select_id: i32) {
        self.draw_requests.push(DrawPreset::Box { matrix, select_id });
    }
    pub fn draw_preset_arrow(&mut self, matrix: [f32; 16], axis: i32, select_id: i32) {
        self.draw_requests.push(DrawPreset::Arrow { matrix, axis, select_id });
    }
    pub fn draw_preset_circle(&mut self, matrix: [f32; 16], axis: i32, select_id: i32) {
        self.draw_requests.push(DrawPreset::Circle { matrix, axis, select_id });
    }

    fn target_type(&self, name: &str) -> Option<&GizmoPropertyType> {
        self.target_types.iter().find(|target| target.name == name)
    }

    /// `rna_gizmo_target_set_prop`: validate the target declaration, the
    /// source property, type agreement, array shape and index, in that
    /// order, then bind. `source` describes the RNA property being bound:
    /// (struct identifier, property identifier, and `Some((type, array
    /// length))` when the property exists; array length is `None` for a
    /// scalar property).
    pub fn target_set_prop(
        &mut self,
        target_propname: &str,
        source: (&str, &str, Option<(PropertyType, Option<i32>)>),
        index: i32,
    ) -> Result<(), String> {
        let target = match self.target_type(target_propname) {
            Some(target) => target.clone(),
            None => {
                return Err(format!(
                    "Gizmo target property '{}.{}' not found",
                    self.type_idname, target_propname
                ))
            }
        };
        let (struct_name, propname, source_info) = source;
        let (prop_type, prop_array_length) = match source_info {
            Some(info) => info,
            None => {
                return Err(format!("Property '{struct_name}.{propname}' not found"));
            }
        };
        if target.data_type != prop_type {
            return Err(format!(
                "Gizmo target '{}.{}' expects '{}', '{}.{}' is '{}'",
                self.type_idname,
                target_propname,
                target.data_type.identifier(),
                struct_name,
                propname,
                prop_type.identifier()
            ));
        }
        match prop_array_length {
            Some(array_length) => {
                if index == -1 && target.array_length != array_length {
                    return Err(format!(
                        "Gizmo target property '{}.{}' expects an array of length {}, found {}",
                        self.type_idname, target_propname, target.array_length, array_length
                    ));
                }
            }
            None => {
                if target.array_length != 1 {
                    return Err(format!(
                        "Gizmo target property '{}.{}' expects an array of length {}",
                        self.type_idname, target_propname, target.array_length
                    ));
                }
            }
        }
        if index >= target.array_length {
            return Err(format!(
                "Gizmo target property '{}.{}', index {} must be below {}",
                self.type_idname, target_propname, index, target.array_length
            ));
        }
        self.bindings.retain(|binding| binding.target != target_propname);
        self.bindings.push(GizmoTargetBinding {
            target: target_propname.to_string(),
            data_struct: struct_name.to_string(),
            property: propname.to_string(),
            index,
        });
        Ok(())
    }

    /// `rna_gizmo_target_set_operator`: bind an operator to a gizmo part.
    /// Unknown operators, and operators without an RNA struct, are
    /// reported distinctly.
    pub fn target_set_operator(
        &mut self,
        operator: &str,
        part_index: i32,
        known_operators: &[(&str, bool)],
    ) -> Result<&GizmoOperatorBinding, String> {
        match known_operators.iter().find(|(name, _)| *name == operator) {
            None => Err(format!("Unknown operator '{operator}'")),
            Some((_, false)) => Err(format!("Operator missing srna '{operator}'")),
            Some((_, true)) => {
                self.operator_bindings
                    .retain(|binding| binding.part_index != part_index);
                self.operator_bindings.push(GizmoOperatorBinding {
                    part_index,
                    operator: operator.to_string(),
                    properties_group: "wmGizmoProperties".to_string(),
                });
                Ok(self.operator_bindings.last().expect("just pushed"))
            }
        }
    }

    /// `rna_gizmo_target_is_valid`.
    pub fn target_is_valid(&self, target_propname: &str) -> Result<bool, String> {
        if self.target_type(target_propname).is_none()
            && !self.bindings.iter().any(|binding| binding.target == target_propname)
        {
            return Err(format!(
                "Gizmo target property '{}.{}' not found",
                self.type_idname, target_propname
            ));
        }
        Ok(self.valid_targets.iter().any(|name| name == target_propname))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gizmo() -> Gizmo {
        Gizmo {
            type_idname: "VIEW3D_GT_move".into(),
            target_types: vec![
                GizmoPropertyType { name: "offset".into(), data_type: PropertyType::Float, array_length: 3 },
                GizmoPropertyType { name: "show".into(), data_type: PropertyType::Boolean, array_length: 1 },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn function_definitions() {
        assert_eq!(FUNCTION_DEFS.len(), 6);
        let draw = find_function("Gizmo", "draw_preset_box").unwrap();
        assert_eq!(draw.callback, "rna_gizmo_draw_preset_box");
        let select_id = draw.parameter("select_id").unwrap();
        assert_eq!(select_id.default_value, Some("-1"));
        assert_eq!(select_id.range, Some(("-1", "INT_MAX")));
        let target = find_function("Gizmo", "target_set_prop").unwrap();
        assert_eq!(target.required_parameters().count(), 3);
    }

    #[test]
    fn draw_presets_record_requests() {
        let mut gizmo = gizmo();
        gizmo.draw_preset_box([0.0; 16], -1);
        gizmo.draw_preset_arrow([1.0; 16], 2, 3);
        gizmo.draw_preset_circle([2.0; 16], 0, -1);
        assert_eq!(gizmo.draw_requests.len(), 3);
    }

    #[test]
    fn target_set_prop_validation_order() {
        let mut gizmo = gizmo();
        // Unknown target.
        assert!(gizmo
            .target_set_prop("nope", ("Object", "location", Some((PropertyType::Float, Some(3)))), -1)
            .unwrap_err()
            .contains("not found"));
        // Type mismatch.
        assert!(gizmo
            .target_set_prop("offset", ("Object", "hide", Some((PropertyType::Boolean, None))), -1)
            .unwrap_err()
            .contains("expects 'FLOAT'"));
        // Array length mismatch when binding the whole array.
        assert!(gizmo
            .target_set_prop("offset", ("Object", "scale", Some((PropertyType::Float, Some(2)))), -1)
            .unwrap_err()
            .contains("expects an array of length 3, found 2"));
        // Scalar source for an array target.
        assert!(gizmo
            .target_set_prop("offset", ("Object", "energy", Some((PropertyType::Float, None))), -1)
            .unwrap_err()
            .contains("expects an array of length 3"));
        // Index out of bounds.
        assert!(gizmo
            .target_set_prop("offset", ("Object", "location", Some((PropertyType::Float, Some(3)))), 3)
            .unwrap_err()
            .contains("index 3 must be below 3"));
        // Happy paths: whole array and single element.
        gizmo
            .target_set_prop("offset", ("Object", "location", Some((PropertyType::Float, Some(3)))), -1)
            .unwrap();
        gizmo
            .target_set_prop("show", ("Object", "hide_viewport", Some((PropertyType::Boolean, None))), -1)
            .unwrap();
        assert_eq!(gizmo.bindings.len(), 2);
    }

    #[test]
    fn operator_binding_reports() {
        let mut gizmo = gizmo();
        assert_eq!(
            gizmo.target_set_operator("mesh.move", 0, &[]).unwrap_err(),
            "Unknown operator 'mesh.move'"
        );
        assert_eq!(
            gizmo.target_set_operator("mesh.move", 0, &[("mesh.move", false)]).unwrap_err(),
            "Operator missing srna 'mesh.move'"
        );
        let binding = gizmo
            .target_set_operator("mesh.move", 0, &[("mesh.move", true)])
            .unwrap()
            .clone();
        assert_eq!(binding.properties_group, "wmGizmoProperties");
    }

    #[test]
    fn target_validity() {
        let mut gizmo = gizmo();
        assert!(gizmo.target_is_valid("nope").is_err());
        assert_eq!(gizmo.target_is_valid("offset"), Ok(false));
        gizmo.valid_targets.push("offset".into());
        assert_eq!(gizmo.target_is_valid("offset"), Ok(true));
    }
}
