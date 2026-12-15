//! RNA editing functions on the `Curves` data-block and the shared
//! `CurvesGeometry` helpers behind them.
//!
//! Validation order and error messages match upstream exactly. The
//! local geometry carries positions, radii and curve types; other
//! attributes are not propagated through resize/reorder here.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_curves_api.cc";
pub const ORIGINAL_LINES: usize = 368;
pub const STATUS: &str = "written-partial: generic attribute propagation in ed::curves resize/reorder/add and BKE geometry comparison approximated over positions/radius/types; depsgraph tag and notifier returned as effect flags";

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


/// Curve types (`DNA_curves_types.h`), also the `set_types` default.
pub const CURVE_TYPE_CATMULL_ROM: i32 = 0;
pub const CURVE_TYPE_POLY: i32 = 1;
pub const CURVE_TYPE_BEZIER: i32 = 2;
pub const CURVE_TYPE_NURBS: i32 = 3;

/// Report sink standing in for `ReportList`.
#[derive(Debug, Default, Clone)]
pub struct ReportList {
    pub errors: Vec<String>,
}

impl ReportList {
    pub fn error(&mut self, message: impl Into<String>) {
        self.errors.push(message.into());
    }
}

/// Local stand-in for `bke::CurvesGeometry`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct CurvesGeometry {
    /// Start offset of each curve, plus a final total (len = curves + 1).
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub radii: Vec<f32>,
    pub curve_types: Vec<i32>,
    pub topology_changed: bool,
}

impl CurvesGeometry {
    pub fn new(sizes: &[i32]) -> Self {
        let mut geo = Self { offsets: vec![0], ..Default::default() };
        for size in sizes {
            let next = geo.offsets.last().copied().unwrap_or(0) + size;
            geo.offsets.push(next);
            geo.curve_types.push(CURVE_TYPE_CATMULL_ROM);
        }
        let total = geo.offsets.last().copied().unwrap_or(0) as usize;
        geo.positions = vec![[0.0; 3]; total];
        geo.radii = vec![0.0; total];
        geo
    }

    pub fn curves_num(&self) -> i32 {
        self.curve_types.len() as i32
    }

    pub fn points_num(&self) -> i32 {
        self.positions.len() as i32
    }

    pub fn curve_size(&self, index: usize) -> i32 {
        self.offsets[index + 1] - self.offsets[index]
    }

    fn rebuild_offsets(&mut self, sizes: &[i32]) {
        self.offsets = Vec::with_capacity(sizes.len() + 1);
        let mut acc = 0;
        self.offsets.push(0);
        for size in sizes {
            acc += size;
            self.offsets.push(acc);
        }
    }

    fn sizes(&self) -> Vec<i32> {
        (0..self.curve_types.len()).map(|i| self.curve_size(i)).collect()
    }
}

/// Validate an optional index list against the curve range, in the
/// upstream order: range, sortedness, duplicates. `None` selects all.
fn indices_to_mask(
    curves_num: i32,
    indices: Option<&[i32]>,
    reports: &mut ReportList,
) -> Option<Vec<i32>> {
    let Some(indices) = indices else {
        return Some((0..curves_num).collect());
    };
    if indices.iter().any(|i| *i < 0 || *i >= curves_num) {
        reports.error("Indices must be in range");
        return None;
    }
    if !indices.windows(2).all(|w| w[0] <= w[1]) {
        reports.error("Indices must be sorted in ascending order");
        return None;
    }
    if indices.windows(2).any(|w| w[0] >= w[1]) {
        reports.error("Indices cannot have duplicates");
        return None;
    }
    Some(indices.to_vec())
}

impl CurvesGeometry {
    pub fn add_curves(&mut self, reports: &mut ReportList, sizes: &[i32]) -> bool {
        if sizes.iter().any(|s| *s < 1) {
            reports.error("Curve sizes must be greater than zero");
            return false;
        }
        for size in sizes {
            let start = *self.offsets.last().unwrap_or(&0);
            self.offsets.push(start + size);
            self.curve_types.push(CURVE_TYPE_CATMULL_ROM);
            self.positions.extend(std::iter::repeat_n([0.0; 3], *size as usize));
            self.radii.extend(std::iter::repeat_n(0.0, *size as usize));
        }
        self.topology_changed = true;
        true
    }

    pub fn remove_curves(&mut self, reports: &mut ReportList, indices: Option<&[i32]>) -> bool {
        let Some(selection) = indices_to_mask(self.curves_num(), indices, reports) else {
            return false;
        };
        let keep: Vec<usize> = (0..self.curve_types.len())
            .filter(|i| !selection.contains(&(*i as i32)))
            .collect();
        self.retain_curves(&keep);
        true
    }

    pub fn resize_curves(
        &mut self,
        reports: &mut ReportList,
        sizes: &[i32],
        indices: Option<&[i32]>,
    ) -> bool {
        if sizes.iter().any(|s| *s < 1) {
            reports.error("Sizes must be greater than zero");
            return false;
        }
        let Some(selection) = indices_to_mask(self.curves_num(), indices, reports) else {
            return false;
        };
        if selection.len() != sizes.len() {
            reports.error("Length of sizes must be the same as the selection size");
            return false;
        }
        let mut new_sizes = self.sizes();
        for (index, size) in selection.iter().zip(sizes) {
            new_sizes[*index as usize] = *size;
        }
        // Rebuild point data: copy the shared prefix of each curve,
        // default-initialise grown tails, trim shrunk ones.
        let mut positions = Vec::new();
        let mut radii = Vec::new();
        for (curve, new_size) in new_sizes.iter().enumerate() {
            let start = self.offsets[curve] as usize;
            let old_size = self.curve_size(curve) as usize;
            for i in 0..*new_size as usize {
                if i < old_size {
                    positions.push(self.positions[start + i]);
                    radii.push(self.radii[start + i]);
                } else {
                    positions.push([0.0; 3]);
                    radii.push(0.0);
                }
            }
        }
        self.positions = positions;
        self.radii = radii;
        self.rebuild_offsets(&new_sizes);
        true
    }

    pub fn reorder_curves(&mut self, reports: &mut ReportList, new_to_old: &[i32]) -> bool {
        if self.curves_num() as usize != new_to_old.len() {
            reports.error("Length of reorder indices must be the same as the number of curves");
            return false;
        }
        if new_to_old.iter().any(|i| *i < 0 || *i >= self.curves_num()) {
            reports.error("Reorder indices must be valid");
            return false;
        }
        let mut seen = std::collections::HashSet::new();
        if !new_to_old.iter().all(|i| seen.insert(*i)) {
            reports.error("Reorder indices must not have duplicates");
            return false;
        }
        let order: Vec<usize> = new_to_old.iter().map(|i| *i as usize).collect();
        self.retain_curves(&order);
        true
    }

    pub fn set_types(
        &mut self,
        reports: &mut ReportList,
        curve_type: i32,
        indices: Option<&[i32]>,
    ) -> bool {
        let Some(selection) = indices_to_mask(self.curves_num(), indices, reports) else {
            return false;
        };
        for index in selection {
            self.curve_types[index as usize] = curve_type;
        }
        true
    }

    /// Keep/reorder curves by old indices, rebuilding all point data.
    fn retain_curves(&mut self, order: &[usize]) {
        let mut positions = Vec::new();
        let mut radii = Vec::new();
        let mut types = Vec::new();
        let mut sizes = Vec::new();
        for curve in order {
            let start = self.offsets[*curve] as usize;
            let size = self.curve_size(*curve);
            sizes.push(size);
            types.push(self.curve_types[*curve]);
            positions.extend_from_slice(&self.positions[start..start + size as usize]);
            radii.extend_from_slice(&self.radii[start..start + size as usize]);
        }
        self.positions = positions;
        self.radii = radii;
        self.curve_types = types;
        self.rebuild_offsets(&sizes);
    }
}

/// Local stand-in for the `Curves` ID: geometry plus user count, which
/// gates the update notifications upstream (importers skip them).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Curves {
    pub geometry: CurvesGeometry,
    pub id_users: i32,
    pub depsgraph_tagged: bool,
    pub notified: bool,
}

impl Curves {
    fn tag_update(&mut self) {
        if self.id_users > 0 {
            self.depsgraph_tagged = true;
            self.notified = true;
        }
    }

    pub fn add_curves(&mut self, reports: &mut ReportList, sizes: &[i32]) {
        if self.geometry.add_curves(reports, sizes) {
            self.tag_update();
        }
    }
    pub fn remove_curves(&mut self, reports: &mut ReportList, indices: Option<&[i32]>) {
        if self.geometry.remove_curves(reports, indices) {
            self.tag_update();
        }
    }
    pub fn resize_curves(&mut self, reports: &mut ReportList, sizes: &[i32], indices: Option<&[i32]>) {
        if self.geometry.resize_curves(reports, sizes, indices) {
            self.tag_update();
        }
    }
    pub fn reorder_curves(&mut self, reports: &mut ReportList, new_to_old: &[i32]) {
        if self.geometry.reorder_curves(reports, new_to_old) {
            self.tag_update();
        }
    }
    pub fn set_types(&mut self, reports: &mut ReportList, curve_type: i32, indices: Option<&[i32]>) {
        if self.geometry.set_types(reports, curve_type, indices) {
            self.tag_update();
        }
    }

    /// `"Same"` when offsets, types and positions match within the
    /// threshold; otherwise a description of the first mismatch.
    pub fn unit_test_compare(&self, other: &Curves, threshold: f32) -> String {
        let (a, b) = (&self.geometry, &other.geometry);
        if a.offsets != b.offsets {
            return format!("Curve offsets differ: {:?} vs {:?}", a.offsets, b.offsets);
        }
        if a.curve_types != b.curve_types {
            return format!("Curve types differ: {:?} vs {:?}", a.curve_types, b.curve_types);
        }
        for (i, (pa, pb)) in a.positions.iter().zip(&b.positions).enumerate() {
            if (0..3).any(|axis| (pa[axis] - pb[axis]).abs() > threshold) {
                return format!("Position {i} differs: {pa:?} vs {pb:?}");
            }
        }
        "Same".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_validate_sizes() {
        let mut geo = CurvesGeometry::new(&[3]);
        let mut reports = ReportList::default();
        assert!(!geo.add_curves(&mut reports, &[0]));
        assert_eq!(reports.errors[0], "Curve sizes must be greater than zero");
        assert!(geo.add_curves(&mut reports, &[2, 4]));
        assert_eq!(geo.offsets, vec![0, 3, 5, 9]);
        assert!(geo.topology_changed);
    }

    #[test]
    fn index_validation_order() {
        let mut geo = CurvesGeometry::new(&[2, 2, 2]);
        let mut reports = ReportList::default();
        assert!(!geo.remove_curves(&mut reports, Some(&[3])));
        assert_eq!(reports.errors.last().unwrap(), "Indices must be in range");
        assert!(!geo.remove_curves(&mut reports, Some(&[2, 0])));
        assert_eq!(reports.errors.last().unwrap(), "Indices must be sorted in ascending order");
        assert!(!geo.remove_curves(&mut reports, Some(&[1, 1])));
        assert_eq!(reports.errors.last().unwrap(), "Indices cannot have duplicates");
        assert!(geo.remove_curves(&mut reports, Some(&[1])));
        assert_eq!(geo.curves_num(), 2);
        assert!(geo.remove_curves(&mut reports, None));
        assert_eq!(geo.curves_num(), 0);
    }

    #[test]
    fn resize_grows_with_defaults_and_trims() {
        let mut geo = CurvesGeometry::new(&[2]);
        geo.positions = vec![[1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        let mut reports = ReportList::default();
        assert!(!geo.resize_curves(&mut reports, &[3, 3], None));
        assert!(geo.resize_curves(&mut reports, &[3], None));
        assert_eq!(geo.positions.len(), 3);
        assert_eq!(geo.positions[2], [0.0; 3]);
        assert!(geo.resize_curves(&mut reports, &[1], Some(&[0])));
        assert_eq!(geo.positions, vec![[1.0, 0.0, 0.0]]);
    }

    #[test]
    fn reorder_and_set_types() {
        let mut curves = Curves { geometry: CurvesGeometry::new(&[2, 3]), id_users: 1, ..Default::default() };
        let mut reports = ReportList::default();
        assert!(!curves.geometry.reorder_curves(&mut reports, &[0, 0]));
        assert!(curves.geometry.reorder_curves(&mut reports, &[1, 0]));
        assert_eq!(curves.geometry.offsets, vec![0, 3, 5]);
        curves.set_types(&mut reports, CURVE_TYPE_BEZIER, Some(&[0]));
        assert_eq!(curves.geometry.curve_types, vec![CURVE_TYPE_BEZIER, CURVE_TYPE_CATMULL_ROM]);
        assert!(curves.depsgraph_tagged && curves.notified);
        assert_eq!(curves.unit_test_compare(&curves.clone(), 0.001), "Same");
    }

    #[test]
    fn no_users_no_notifications() {
        let mut curves = Curves { geometry: CurvesGeometry::new(&[2]), id_users: 0, ..Default::default() };
        let mut reports = ReportList::default();
        curves.add_curves(&mut reports, &[2]);
        assert!(!curves.depsgraph_tagged);
    }

    #[test]
    fn function_definitions() {
        assert_eq!(FUNCTIONS.len(), 6);
        let set_types = FUNCTIONS.iter().find(|f| f.identifier == "set_types").unwrap();
        assert_eq!(set_types.params[0].default_value, "CURVE_TYPE_CATMULL_ROM");
        assert_eq!(enum_value("rna_enum_curves_type_items", "BEZIER"), Some(2));
    }
}

// Definition tables extracted from the original builder calls in this file.
pub const STRUCTS: &[StructDef] = &[
];
pub const PROPERTIES: &[PropDef] = &[
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "Curves", identifier: "add_curves", callback: "rna_Curves_add_curves", description: "", flags: "use_reports", params: &[
        PropDef { struct_name: "Curves", identifier: "sizes", kind: "int_array", subtype: "", label: "Sizes", description: "The number of points in each curve", sdna: "", range: "0, INT_MAX", soft_range: "1, 10000", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "dynamic; required", args: "1" },
    ] },
    FunctionDef { struct_name: "Curves", identifier: "remove_curves", callback: "rna_Curves_remove_curves", description: "Remove all curves. If indices are provided, remove only the curves with the given indices.", flags: "use_reports", params: &[
        PropDef { struct_name: "Curves", identifier: "indices", kind: "int_array", subtype: "", label: "Indices", description: "The indices of the curves to remove", sdna: "", range: "0, INT_MAX", soft_range: "0, 10000", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "dynamic", args: "1" },
    ] },
    FunctionDef { struct_name: "Curves", identifier: "resize_curves", callback: "rna_Curves_resize_curves", description: "Resize all existing curves. If indices are provided, resize only the curves with the given indices. If the new size for a curve is smaller, the curve is trimmed. If the new size for a curve is larger, the new end values are default initialized.", flags: "use_reports", params: &[
        PropDef { struct_name: "Curves", identifier: "sizes", kind: "int_array", subtype: "", label: "Sizes", description: "The number of points in each curve", sdna: "", range: "1, INT_MAX", soft_range: "1, 10000", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "dynamic; required", args: "1" },
        PropDef { struct_name: "Curves", identifier: "indices", kind: "int_array", subtype: "", label: "Indices", description: "The indices of the curves to resize", sdna: "", range: "0, INT_MAX", soft_range: "0, 10000", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "dynamic", args: "1" },
    ] },
    FunctionDef { struct_name: "Curves", identifier: "reorder_curves", callback: "rna_Curves_reorder_curves", description: "Reorder the curves by the new indices.", flags: "use_reports", params: &[
        PropDef { struct_name: "Curves", identifier: "new_indices", kind: "int_array", subtype: "", label: "New indices", description: "The new index for each of the curves", sdna: "", range: "0, INT_MAX", soft_range: "0, 10000", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "dynamic; required", args: "1" },
    ] },
    FunctionDef { struct_name: "Curves", identifier: "set_types", callback: "rna_Curves_set_types", description: "Set the curve type. If indices are provided, set only the types with the given curve indices.", flags: "use_reports", params: &[
        PropDef { struct_name: "Curves", identifier: "type", kind: "enum", subtype: "", label: "Type", description: "", sdna: "", range: "", soft_range: "", default_value: "CURVE_TYPE_CATMULL_ROM", step: "", precision: "", enum_items: "rna_enum_curves_type_items", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
        PropDef { struct_name: "Curves", identifier: "indices", kind: "int_array", subtype: "", label: "Indices", description: "The indices of the curves to resize", sdna: "", range: "0, INT_MAX", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "dynamic", args: "1" },
    ] },
    FunctionDef { struct_name: "Curves", identifier: "unit_test_compare", callback: "rna_Curves_unit_test_compare", description: "", flags: "", params: &[
        PropDef { struct_name: "Curves", identifier: "curves", kind: "pointer", subtype: "", label: "", description: "Curves to compare to", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "Curves", flags: "", args: "" },
        PropDef { struct_name: "Curves", identifier: "threshold", kind: "float", subtype: "PROP_FACTOR", label: "Threshold", description: "Comparison tolerance threshold", sdna: "", range: "0.0f, FLT_MAX", soft_range: "", default_value: "FLT_EPSILON * 60", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
        PropDef { struct_name: "Curves", identifier: "result", kind: "string", subtype: "", label: "Return value", description: "String description of result of comparison", sdna: "", range: "", soft_range: "", default_value: "\"nothing\"", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "maxlength(64); function_return", args: "" },
    ] },
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("rna_enum_curves_type_items", &[
        EnumItem { value: 0, identifier: "CATMULL_ROM", icon: "0", name: "Catmull Rom", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "POLY", icon: "0", name: "Poly", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "BEZIER", icon: "0", name: "Bézier", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "NURBS", icon: "0", name: "NURBS", description: "", kind: "item" },
    ]),
];
