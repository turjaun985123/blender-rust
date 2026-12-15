//! RNA definitions for lattice API functions (transform, GPU tag, unit-test compare).
//!
//! Port of the upstream makesrna file: struct/property/function
//! definitions as data tables, plus the runtime accessor behaviour
//! implemented over local stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_lattice_api.cc";
pub const ORIGINAL_LINES: usize = 89;
pub const STATUS: &str = "written-partial: geometry comparison and GPU batch-cache dirtying run over a local lattice model instead of BKE geometry compare and the real batch cache";

/// One entry of an RNA enum item table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnumItem {
    /// Numeric value from the DNA enum (None only for separator rows).
    pub value: Option<i32>,
    /// C expression the value came from, kept for traceability.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA property (or function parameter) definition metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, string, enum, pointer, collection, *_array.
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA field name, empty when the property is purely computed.
    pub sdna: &'static str,
    /// DNA flag/bit expression for boolean properties, empty otherwise.
    pub sdna_flag: &'static str,
    pub subtype: &'static str,
    /// Array dimensions as written upstream, empty for scalars.
    pub array_dims: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_raw: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub soft_range_raw: &'static str,
    pub default_raw: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    pub maxlength: &'static str,
    /// Remaining builder modifiers, e.g. "editable=false", "never_null",
    /// "conditional:<condition>" for conditionally defined properties.
    pub flags: &'static [&'static str],
    /// Positional get/set/length/lookup callback names ("" = none).
    pub funcs: &'static [&'static str],
    /// Update callback arguments as written upstream.
    pub update: &'static str,
    /// Enum item table name for enum properties.
    pub enum_items: &'static str,
    pub struct_type: &'static str,
    pub translation_context: &'static str,
    pub icon: &'static str,
}

/// RNA function definition on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub call: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// RNA struct definition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub refine_func: &'static str,
    pub path_func: &'static str,
    pub flags: &'static [&'static str],
    /// Shared definition helpers applied to this struct, with arguments.
    pub common: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

/// Look a struct definition up by RNA name.
pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look a property definition up on a struct by identifier.
pub fn property_def(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    struct_def(struct_name)?.properties.iter().find(|p| p.identifier == identifier)
}

/// Clamp `value` into a property hard range when one is defined.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Find an enum item by identifier in a table.
pub fn enum_item<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

/// Properties added by shared helper `RNA_api_lattice(rna::StructBuilder srna)`.
pub const COMMON_RNA_API_LATTICE: &[PropDef] = &[];

/// Functions added by shared helper `RNA_api_lattice`.
pub const COMMON_RNA_API_LATTICE_FUNCTIONS: &[FuncDef] = &[
    FuncDef {
        identifier: "transform",
        call: "rna_Lattice_transform",
        description: "Transform lattice by a matrix",
        flags: &[],
        params: &[
            PropDef {
                identifier: "matrix",
                kind: "float_array",
                label: "",
                description: "Matrix",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_MATRIX",
                array_dims: "{4, 4}",
                range: None,
                range_raw: "",
                soft_range: Some((0.0, 0.0)),
                soft_range_raw: "0.0f, 0.0f",
                default_raw: "",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &["required"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "shape_keys",
                kind: "bool",
                label: "",
                description: "Transform Shape Keys",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
    },
    FuncDef {
        identifier: "update_gpu_tag",
        call: "rna_Lattice_update_gpu_tag",
        description: "",
        flags: &[],
        params: &[],
    },
    FuncDef {
        identifier: "unit_test_compare",
        call: "rna_Lattice_unit_test_compare",
        description: "",
        flags: &[],
        params: &[
            PropDef {
                identifier: "lattice",
                kind: "pointer",
                label: "",
                description: "Lattice to compare to",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "Lattice",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "threshold",
                kind: "float",
                label: "Threshold",
                description: "Comparison tolerance threshold",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 3.4028234663852886e+38)),
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "FLT_EPSILON * 60",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "result",
                kind: "string",
                label: "Return value",
                description: "String description of result of comparison",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "\"nothing\"",
                step: "",
                precision: "",
                maxlength: "64",
                flags: &["function_return"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
    },
];

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
];

// ---- Local model and runtime behaviour ----

/// Stand-in for the DNA lattice data the API functions operate on.
#[derive(Debug, Clone, PartialEq)]
pub struct Lattice {
    /// Deformed control-point positions (`BPoint.vec` upstream).
    pub points: Vec<[f32; 3]>,
    /// Shape-key point positions, transformed only on request.
    pub shape_key_points: Vec<[f32; 3]>,
    /// Set by `update_gpu_tag`; cleared by whoever rebuilds the batch.
    pub gpu_batch_dirty: bool,
    /// Depsgraph tags recorded by the update paths, in order.
    pub update_tags: Vec<&'static str>,
}

impl Lattice {
    pub fn new(points: Vec<[f32; 3]>) -> Self {
        Self { points, shape_key_points: Vec::new(), gpu_batch_dirty: false, update_tags: Vec::new() }
    }
}

/// Apply a 4x4 matrix to one point. The flat array follows the upstream
/// convention `mat[column * 4 + row]`, matching `mul_v3_m4v3`.
pub fn transform_point(mat: &[f32; 16], v: [f32; 3]) -> [f32; 3] {
    [
        mat[0] * v[0] + mat[4] * v[1] + mat[8] * v[2] + mat[12],
        mat[1] * v[0] + mat[5] * v[1] + mat[9] * v[2] + mat[13],
        mat[2] * v[0] + mat[6] * v[1] + mat[10] * v[2] + mat[14],
    ]
}

/// `rna_Lattice_transform`: transform the lattice points (and, when asked,
/// the shape-key points) and tag the ID for a depsgraph update.
pub fn lattice_transform(lattice: &mut Lattice, mat: &[f32; 16], shape_keys: bool) {
    for p in &mut lattice.points {
        *p = transform_point(mat, *p);
    }
    if shape_keys {
        for p in &mut lattice.shape_key_points {
            *p = transform_point(mat, *p);
        }
    }
    lattice.update_tags.push("DEG_id_tag_update(0)");
}

/// `rna_Lattice_update_gpu_tag`: mark the GPU batch cache fully dirty.
pub fn lattice_update_gpu_tag(lattice: &mut Lattice) {
    lattice.gpu_batch_dirty = true;
}

/// `rna_Lattice_unit_test_compare`: "Same" when both lattices agree within
/// `threshold`, otherwise a description of the first mismatch found.
pub fn lattice_unit_test_compare(a: &Lattice, b: &Lattice, threshold: f32) -> String {
    if a.points.len() != b.points.len() {
        return format!("point count differs: {} vs {}", a.points.len(), b.points.len());
    }
    for (i, (pa, pb)) in a.points.iter().zip(b.points.iter()).enumerate() {
        for axis in 0..3 {
            if (pa[axis] - pb[axis]).abs() > threshold {
                return format!(
                    "point {i} axis {axis} differs: {} vs {} (threshold {threshold})",
                    pa[axis], pb[axis]
                );
            }
        }
    }
    "Same".to_string()
}

/// Default comparison threshold from the function definition
/// (`FLT_EPSILON * 60` upstream).
pub const UNIT_TEST_COMPARE_DEFAULT_THRESHOLD: f32 = f32::EPSILON * 60.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_moves_points_and_optionally_shape_keys() {
        let mut lat = Lattice::new(vec![[1.0, 2.0, 3.0]]);
        lat.shape_key_points = vec![[0.0, 0.0, 0.0]];
        // Translation by (10, 0, 0) in column-major layout.
        let mut mat = [0.0f32; 16];
        mat[0] = 1.0;
        mat[5] = 1.0;
        mat[10] = 1.0;
        mat[15] = 1.0;
        mat[12] = 10.0;
        lattice_transform(&mut lat, &mat, false);
        assert_eq!(lat.points[0], [11.0, 2.0, 3.0]);
        assert_eq!(lat.shape_key_points[0], [0.0, 0.0, 0.0]);
        lattice_transform(&mut lat, &mat, true);
        assert_eq!(lat.shape_key_points[0], [10.0, 0.0, 0.0]);
        assert_eq!(lat.update_tags.len(), 2);
    }

    #[test]
    fn compare_reports_same_and_mismatch() {
        let a = Lattice::new(vec![[0.0, 0.0, 0.0]]);
        let b = Lattice::new(vec![[0.001, 0.0, 0.0]]);
        assert_eq!(lattice_unit_test_compare(&a, &a, 0.0), "Same");
        assert!(lattice_unit_test_compare(&a, &b, 0.0001).contains("point 0"));
        let c = Lattice::new(vec![]);
        assert!(lattice_unit_test_compare(&a, &c, 1.0).contains("point count"));
    }

    #[test]
    fn api_function_table_is_complete() {
        let names: Vec<&str> =
            COMMON_RNA_API_LATTICE_FUNCTIONS.iter().map(|f| f.identifier).collect();
        assert_eq!(names, ["transform", "update_gpu_tag", "unit_test_compare"]);
        let cmp = &COMMON_RNA_API_LATTICE_FUNCTIONS[2];
        let threshold = cmp.params.iter().find(|p| p.identifier == "threshold").unwrap();
        assert_eq!(threshold.default_raw, "FLT_EPSILON * 60");
        assert!(cmp.params.iter().any(|p| p.flags.contains(&"function_return")));
    }
}
