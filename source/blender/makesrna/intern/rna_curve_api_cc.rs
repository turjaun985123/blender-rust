//! RNA functions on `Curve` and `Spline` (`RNA_api_curve[_nurb]`).
//!
//! Transform, material-index validation, spline length and the NURBS
//! validity message are implemented over a local spline model. Length
//! uses polygonal approximation of the sampled spline, as documented
//! upstream; exact BKE evaluation (knots, bevel, shape keys) is not
//! reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_curve_api.cc";
pub const ORIGINAL_LINES: usize = 137;
pub const STATUS: &str = "written-partial: BKE_curve_transform shape-key/keyframe handling and exact BKE_nurb_calc_length evaluation approximated (sampled polyline); depsgraph tag and GPU batch-cache dirty returned as effect flags";

// Shared local stand-ins for the RNA builder surface. Each converted file
// carries its own copy; module wiring and deduplication are a later phase.

/// One entry of an RNA enum property item table. Headings and separators
/// keep `kind` set accordingly and carry no identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    /// Icon constant name as written upstream (`"0"` when none).
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// `"item"`, `"heading"` or `"separator"`.
    pub kind: &'static str,
}

/// An RNA struct definition (`add_struct` plus its chained calls).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub path_func: &'static str,
    /// Remaining chained builder calls, verbatim, `; `-separated.
    pub flags: &'static str,
}

/// An RNA property definition, or a function parameter when nested in a
/// [`FunctionDef`]. Empty strings mean the builder call was not made;
/// ranges/defaults keep the exact upstream expression text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// Builder kind: bool/int/float/enum/string/pointer/collection/array.
    pub kind: &'static str,
    /// `PROP_*` subtype, empty when none was given.
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA binding, e.g. `sdna:flag,PROF_USE_CLIP` or `sdna_negative:...`.
    pub sdna: &'static str,
    pub range: &'static str,
    pub soft_range: &'static str,
    pub default_value: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    /// Name of the enum item table in [`ENUM_TABLES`], when static.
    pub enum_items: &'static str,
    /// Getter/setter/item-function callback names, verbatim.
    pub funcs: &'static str,
    /// Update callback / notifier expression, verbatim.
    pub update: &'static str,
    pub editable: &'static str,
    pub struct_type: &'static str,
    /// Remaining chained builder calls, verbatim, `; `-separated.
    pub flags: &'static str,
    /// Extra positional builder arguments (array size, subtype, ...).
    pub args: &'static str,
}

/// An RNA function definition (`add_function`) with its parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub flags: &'static str,
    pub params: &'static [PropDef],
}

/// Look up a property definition by owning struct and identifier.
pub fn find_property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES
        .iter()
        .find(|p| p.struct_name == struct_name && p.identifier == identifier)
}

/// Look up a struct definition by name.
pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look up a static enum item table by its upstream variable name.
pub fn enum_table(name: &str) -> Option<&'static [EnumItem]> {
    ENUM_TABLES.iter().find(|(n, _)| *n == name).map(|(_, items)| *items)
}

/// Identifier for an enum value, skipping headings/separators.
pub fn enum_identifier(table: &str, value: i32) -> Option<&'static str> {
    enum_table(table)?
        .iter()
        .find(|i| i.kind == "item" && i.value == value)
        .map(|i| i.identifier)
}

/// Value for an enum identifier, skipping headings/separators.
pub fn enum_value(table: &str, identifier: &str) -> Option<i32> {
    enum_table(table)?
        .iter()
        .find(|i| i.kind == "item" && i.identifier == identifier)
        .map(|i| i.value)
}


/// Spline types (`eNurbType`).
pub const CU_POLY: i32 = 0;
pub const CU_BEZIER: i32 = 1;
pub const CU_NURBS: i32 = 4;
/// Knot flags (`eNurbKnotFlag`).
pub const CU_NURB_CYCLIC: i32 = 1 << 0;
pub const CU_NURB_ENDPOINT: i32 = 1 << 1;
pub const CU_NURB_BEZIER: i32 = 1 << 2;
/// Handle types that become aligned under non-uniform scale.
pub const HD_AUTO: i32 = 1;
pub const HD_ALIGN: i32 = 3;
pub const HD_AUTO_ANIM: i32 = 4;

/// One spline point. Bezier points use all three vectors; other spline
/// types use `co` (with `w` as the NURBS weight).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplinePoint {
    pub handle_left: [f32; 3],
    pub co: [f32; 3],
    pub handle_right: [f32; 3],
    pub radius: f32,
    pub w: f32,
    pub h1: i32,
    pub h2: i32,
    pub material_index: i32,
}

impl Default for SplinePoint {
    fn default() -> Self {
        Self {
            handle_left: [0.0; 3],
            co: [0.0; 3],
            handle_right: [0.0; 3],
            radius: 1.0,
            w: 1.0,
            h1: HD_AUTO,
            h2: HD_AUTO,
            material_index: 0,
        }
    }
}

/// Local stand-in for `Nurb`.
#[derive(Debug, Clone, PartialEq)]
pub struct Nurb {
    pub spline_type: i32,
    pub points: Vec<SplinePoint>,
    pub pntsv: i32,
    pub orderu: i32,
    pub orderv: i32,
    pub flagu: i32,
    pub flagv: i32,
    pub resolution_u: i32,
    pub material_index: i32,
}

impl Default for Nurb {
    fn default() -> Self {
        Self {
            spline_type: CU_POLY,
            points: Vec::new(),
            pntsv: 1,
            orderu: 4,
            orderv: 4,
            flagu: 0,
            flagv: 0,
            resolution_u: 12,
            material_index: 0,
        }
    }
}

impl Nurb {
    pub fn pntsu(&self) -> i32 {
        self.points.len() as i32
    }

    /// Polygonal length. `resolution == 0` falls back to `resolution_u`,
    /// matching the parameter documentation.
    pub fn calc_length(&self, resolution: i32) -> f32 {
        let resolution = if resolution == 0 { self.resolution_u } else { resolution }.max(1);
        let sampled = self.sample(resolution);
        sampled
            .windows(2)
            .map(|pair| {
                let dx = pair[1][0] - pair[0][0];
                let dy = pair[1][1] - pair[0][1];
                let dz = pair[1][2] - pair[0][2];
                (dx * dx + dy * dy + dz * dz).sqrt()
            })
            .sum()
    }

    fn sample(&self, resolution: i32) -> Vec<[f32; 3]> {
        if self.points.len() < 2 {
            return self.points.iter().map(|p| p.co).collect();
        }
        if self.spline_type != CU_BEZIER {
            // Poly/NURBS control polygon (NURBS basis evaluation omitted).
            let mut pts: Vec<[f32; 3]> = self.points.iter().map(|p| p.co).collect();
            if self.flagu & CU_NURB_CYCLIC != 0 {
                pts.push(self.points[0].co);
            }
            return pts;
        }
        let mut out = Vec::new();
        let segments = self.points.len() - 1 + usize::from(self.flagu & CU_NURB_CYCLIC != 0);
        for seg in 0..segments {
            let a = &self.points[seg % self.points.len()];
            let b = &self.points[(seg + 1) % self.points.len()];
            for step in 0..resolution {
                let t = step as f32 / resolution as f32;
                out.push(cubic(a.co, a.handle_right, b.handle_left, b.co, t));
            }
        }
        out.push(self.points[self.points.len() - 1].co);
        out
    }

    /// Validity message for direction 0 (U) or 1 (V); empty when valid.
    /// Mirrors the upstream checks and message wording.
    pub fn valid_message(&self, direction: i32) -> String {
        let is_surf = self.pntsv > 1;
        let (pnts, order, flag) = if direction == 0 {
            (self.pntsu(), self.orderu, self.flagu)
        } else {
            (self.pntsv, self.orderv, self.flagv)
        };
        if pnts <= 1 {
            // Curves have a single V row; that is not an error.
            if direction == 1 {
                return String::new();
            }
            return "At least two points required".to_owned();
        }
        if self.spline_type == CU_NURBS {
            if pnts < order {
                return "Must have more control points than Order".to_owned();
            }
            if flag & CU_NURB_BEZIER != 0 {
                let mut points_needed = 0;
                if flag & CU_NURB_CYCLIC != 0 {
                    let remainder = pnts % (order - 1);
                    points_needed = if remainder > 0 { order - 1 - remainder } else { 0 };
                } else if flag & CU_NURB_ENDPOINT == 0 && pnts <= order {
                    points_needed = order + 1 - pnts;
                }
                if points_needed != 0 {
                    return if is_surf {
                        format!(
                            "{points_needed} more {} row(s) needed for Bézier",
                            if direction == 0 { "U" } else { "V" }
                        )
                    } else {
                        format!("{points_needed} more point(s) needed for Bézier")
                    };
                }
            }
        }
        String::new()
    }
}

fn cubic(p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], p3: [f32; 3], t: f32) -> [f32; 3] {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    [
        a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0],
        a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1],
        a * p0[2] + b * p1[2] + c * p2[2] + d * p3[2],
    ]
}

/// Local stand-in for the `Curve` data-block pieces these functions use.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Curve {
    pub splines: Vec<Nurb>,
    pub material_count: i32,
    /// Set where upstream tags the ID for depsgraph update.
    pub depsgraph_tagged: bool,
    /// Set by `update_gpu_tag` (batch cache dirty, all).
    pub gpu_batch_dirty: bool,
}

impl Curve {
    /// Transform every point (and Bezier handle) by a 4x4 matrix given
    /// in row-major order as RNA passes it. Radii scale by the matrix
    /// scale; auto handles become aligned under non-uniform scale.
    /// `shape_keys` is accepted for signature parity; key data is not
    /// modelled locally.
    pub fn transform(&mut self, matrix: &[f32; 16], _shape_keys: bool) {
        let col_len = |c: usize| {
            (matrix[c] * matrix[c] + matrix[4 + c] * matrix[4 + c] + matrix[8 + c] * matrix[8 + c])
                .sqrt()
        };
        let (sx, sy, sz) = (col_len(0), col_len(1), col_len(2));
        let uniform = (sx - sy).abs() < 1e-6 && (sy - sz).abs() < 1e-6;
        let unit_scale = sx;
        let apply = |v: &mut [f32; 3]| {
            let [x, y, z] = *v;
            *v = [
                matrix[0] * x + matrix[1] * y + matrix[2] * z + matrix[3],
                matrix[4] * x + matrix[5] * y + matrix[6] * z + matrix[7],
                matrix[8] * x + matrix[9] * y + matrix[10] * z + matrix[11],
            ];
        };
        for spline in &mut self.splines {
            for point in &mut spline.points {
                if spline.spline_type == CU_BEZIER {
                    apply(&mut point.handle_left);
                    apply(&mut point.handle_right);
                    if !uniform
                        && (matches!(point.h1, HD_AUTO | HD_AUTO_ANIM)
                            || matches!(point.h2, HD_AUTO | HD_AUTO_ANIM))
                    {
                        point.h1 = HD_ALIGN;
                        point.h2 = HD_ALIGN;
                    }
                }
                apply(&mut point.co);
                point.radius *= unit_scale;
            }
        }
        self.depsgraph_tagged = true;
    }

    /// Clamp spline/point material indices into range, resetting
    /// invalid ones to 0. Returns true when anything was corrected.
    pub fn validate_material_indices(&mut self) -> bool {
        let mut corrected = false;
        let valid = |index: i32| index >= 0 && index < self.material_count.max(1);
        for spline in &mut self.splines {
            if !valid(spline.material_index) {
                spline.material_index = 0;
                corrected = true;
            }
            for point in &mut spline.points {
                if !valid(point.material_index) {
                    point.material_index = 0;
                    corrected = true;
                }
            }
        }
        corrected
    }

    pub fn update_gpu_tag(&mut self) {
        self.gpu_batch_dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn poly(points: &[[f32; 3]]) -> Nurb {
        Nurb {
            points: points.iter().map(|co| SplinePoint { co: *co, ..Default::default() }).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn length_of_polyline() {
        let nu = poly(&[[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [3.0, 4.0, 0.0]]);
        assert_eq!(nu.calc_length(0), 7.0);
    }

    #[test]
    fn valid_messages() {
        let mut nu = poly(&[[0.0; 3]]);
        assert_eq!(nu.valid_message(0), "At least two points required");
        assert_eq!(nu.valid_message(1), "");
        nu.spline_type = CU_NURBS;
        nu.points = vec![SplinePoint::default(); 3];
        nu.orderu = 4;
        assert_eq!(nu.valid_message(0), "Must have more control points than Order");
        nu.points = vec![SplinePoint::default(); 4];
        nu.flagu = CU_NURB_BEZIER;
        assert_eq!(nu.valid_message(0), "1 more point(s) needed for Bézier");
        nu.flagu = CU_NURB_BEZIER | CU_NURB_ENDPOINT;
        assert_eq!(nu.valid_message(0), "");
    }

    #[test]
    fn transform_moves_points_and_tags() {
        let mut curve = Curve { splines: vec![poly(&[[1.0, 0.0, 0.0]])], material_count: 1, ..Default::default() };
        let mut mat = [0.0f32; 16];
        mat[0] = 2.0; mat[5] = 2.0; mat[10] = 2.0; mat[15] = 1.0; mat[3] = 10.0;
        curve.transform(&mat, false);
        assert_eq!(curve.splines[0].points[0].co, [12.0, 0.0, 0.0]);
        assert_eq!(curve.splines[0].points[0].radius, 2.0);
        assert!(curve.depsgraph_tagged);
        curve.update_gpu_tag();
        assert!(curve.gpu_batch_dirty);
    }

    #[test]
    fn material_validation_reports_corrections() {
        let mut curve = Curve { splines: vec![poly(&[[0.0; 3]])], material_count: 2, ..Default::default() };
        curve.splines[0].material_index = 5;
        assert!(curve.validate_material_indices());
        assert_eq!(curve.splines[0].material_index, 0);
        assert!(!curve.validate_material_indices());
    }

    #[test]
    fn function_definitions() {
        assert_eq!(FUNCTIONS.len(), 5);
        let calc = FUNCTIONS.iter().find(|f| f.identifier == "calc_length").unwrap();
        assert_eq!(calc.struct_name, "Spline");
        assert_eq!(calc.params[0].range, "0, 1024");
    }
}

// Definition tables extracted from the original builder calls in this file.
pub const STRUCTS: &[StructDef] = &[
];
pub const PROPERTIES: &[PropDef] = &[
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "Curve", identifier: "transform", callback: "rna_Curve_transform", description: "Transform curve by a matrix", flags: "", params: &[
        PropDef { struct_name: "Curve", identifier: "matrix", kind: "float_array", subtype: "PROP_MATRIX", label: "", description: "Matrix", sdna: "", range: "", soft_range: "0.0f, 0.0f", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "{4, 4}, PROP_MATRIX" },
        PropDef { struct_name: "Curve", identifier: "shape_keys", kind: "bool", subtype: "", label: "", description: "Transform Shape Keys", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
    ] },
    FunctionDef { struct_name: "Curve", identifier: "validate_material_indices", callback: "BKE_curve_material_index_validate", description: "Validate material indices of splines or letters, return True when the curve has had invalid indices corrected (to default 0)", flags: "", params: &[
        PropDef { struct_name: "Curve", identifier: "result", kind: "bool", subtype: "", label: "Result", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "function_return", args: "" },
    ] },
    FunctionDef { struct_name: "Curve", identifier: "update_gpu_tag", callback: "rna_Curve_update_gpu_tag", description: "", flags: "", params: &[
    ] },
    FunctionDef { struct_name: "Spline", identifier: "calc_length", callback: "rna_Nurb_calc_length", description: "Calculate spline length", flags: "", params: &[
        PropDef { struct_name: "Spline", identifier: "resolution", kind: "int", subtype: "", label: "Resolution", description: "Spline resolution to be used, 0 defaults to the resolution_u", sdna: "", range: "0, 1024", soft_range: "0, 64", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
        PropDef { struct_name: "Spline", identifier: "length", kind: "float", subtype: "PROP_DISTANCE", label: "Length", description: "Length of the polygonally approximated spline", sdna: "", range: "0.0f, FLT_MAX", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "function_return", args: "PROP_DISTANCE" },
    ] },
    FunctionDef { struct_name: "Spline", identifier: "valid_message", callback: "rna_Nurb_valid_message", description: "Return the message", flags: "", params: &[
        PropDef { struct_name: "Spline", identifier: "direction", kind: "int", subtype: "", label: "Direction", description: "The direction where 0-1 maps to U-V", sdna: "", range: "0, 1", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
        PropDef { struct_name: "Spline", identifier: "result", kind: "string", subtype: "", label: "Return value", description: "The message or an empty string when there is no error", sdna: "", range: "", soft_range: "", default_value: "\"nothing\"", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "maxlength(64); allocated; output; never_null(false)", args: "" },
    ] },
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
];
