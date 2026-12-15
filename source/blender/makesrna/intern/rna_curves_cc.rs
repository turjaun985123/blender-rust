//! RNA `Curves` data-block: curve slices, points, and direct access to
//! the built-in position/offset/normal data.
//!
//! Index/lookup/path logic and the radius attribute accessors are
//! implemented over a local geometry. Normals are computed with a
//! simple tangent frame; the upstream minimum-twist/Z-up/free modes
//! need the evaluated curve data.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_curves.cc";
pub const ORIGINAL_LINES: usize = 573;
pub const STATUS: &str = "written-partial: point normals approximated with a tangent frame (no minimum-twist/Z-up/custom-normal evaluation); attributes/animdata common properties and RNA_api_curves are defined in sibling files; depsgraph/notifier returned as effect flags";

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


/// Curve type / handle type / normal mode values (`DNA_curves_types.h`).
pub const CURVE_TYPE_CATMULL_ROM: i32 = 0;
pub const CURVE_TYPE_POLY: i32 = 1;
pub const CURVE_TYPE_BEZIER: i32 = 2;
pub const CURVE_TYPE_NURBS: i32 = 3;
pub const BEZIER_HANDLE_FREE: i32 = 0;
pub const BEZIER_HANDLE_AUTO: i32 = 1;
pub const BEZIER_HANDLE_VECTOR: i32 = 2;
pub const BEZIER_HANDLE_ALIGN: i32 = 3;
pub const NORMAL_MODE_MINIMUM_TWIST: i32 = 0;
pub const NORMAL_MODE_Z_UP: i32 = 1;
pub const NORMAL_MODE_FREE: i32 = 2;
/// `Curves.flag` / `Curves.symmetry` bits.
pub const CV_SCULPT_COLLISION_ENABLED: i32 = 1 << 1;
pub const CURVES_SYMMETRY_X: i32 = 1 << 0;
pub const CURVES_SYMMETRY_Y: i32 = 1 << 1;
pub const CURVES_SYMMETRY_Z: i32 = 1 << 2;
/// Attribute domains used by `selection_domain` (`AttrDomain`).
pub const ATTR_DOMAIN_POINT: i32 = 0;
pub const ATTR_DOMAIN_CURVE: i32 = 4;

/// Local stand-in for the `Curves` ID and its geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct Curves {
    /// Curve start offsets plus final total (len = curves + 1).
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    /// `radius` point attribute; absent entries read as 0 upstream,
    /// and writing creates the attribute.
    pub radii: Option<Vec<f32>>,
    pub materials: Vec<Option<String>>,
    pub surface: Option<String>,
    pub surface_uv_map: String,
    pub symmetry: i32,
    pub flag: i32,
    pub selection_domain: i32,
    pub surface_collision_distance: f32,
    pub id_users: i32,
    pub depsgraph_tagged: bool,
    pub notified: bool,
}

impl Default for Curves {
    fn default() -> Self {
        Self {
            offsets: vec![0],
            positions: Vec::new(),
            radii: None,
            materials: Vec::new(),
            surface: None,
            surface_uv_map: String::new(),
            symmetry: 0,
            flag: 0,
            selection_domain: ATTR_DOMAIN_POINT,
            surface_collision_distance: 0.0,
            id_users: 0,
            depsgraph_tagged: false,
            notified: false,
        }
    }
}

impl Curves {
    pub fn from_sizes(sizes: &[i32]) -> Self {
        let mut curves = Self::default();
        for size in sizes {
            let next = curves.offsets.last().copied().unwrap_or(0) + size;
            curves.offsets.push(next);
        }
        let total = curves.offsets.last().copied().unwrap_or(0) as usize;
        curves.positions = vec![[0.0; 3]; total];
        curves
    }

    pub fn curves_num(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    pub fn points_num(&self) -> usize {
        self.positions.len()
    }

    // -- collection lengths / lookups (bounds-checked like upstream) --

    pub fn curve_offset_data_length(&self) -> usize {
        self.curves_num() + 1
    }

    pub fn curve_offset_data_lookup(&self, index: i32) -> Option<i32> {
        if index < 0 || index as usize >= self.curve_offset_data_length() {
            return None;
        }
        Some(self.offsets[index as usize])
    }

    pub fn curves_length(&self) -> usize {
        self.curves_num()
    }

    pub fn curves_lookup(&self, index: i32) -> Option<CurveSlice<'_>> {
        if index < 0 || index as usize >= self.curves_num() {
            return None;
        }
        Some(CurveSlice { curves: self, index: index as usize })
    }

    pub fn position_data_length(&self) -> usize {
        self.points_num()
    }

    pub fn position_data_lookup(&self, index: i32) -> Option<[f32; 3]> {
        if index < 0 || index as usize >= self.points_num() {
            return None;
        }
        Some(self.positions[index as usize])
    }

    pub fn points_lookup(&self, index: i32) -> Option<CurvePoint<'_>> {
        if index < 0 || index as usize >= self.points_num() {
            return None;
        }
        Some(CurvePoint { curves: self, index: index as usize })
    }

    // -- point accessors --

    pub fn point_position(&self, index: usize) -> [f32; 3] {
        self.positions[index]
    }

    pub fn set_point_position(&mut self, index: usize, value: [f32; 3]) {
        self.positions[index] = value;
    }

    /// Radius reads through the attribute with a 0 default.
    pub fn point_radius(&self, index: usize) -> f32 {
        self.radii.as_ref().and_then(|r| r.get(index)).copied().unwrap_or(0.0)
    }

    /// Writing a radius creates the attribute when missing.
    pub fn set_point_radius(&mut self, index: usize, value: f32) {
        let radii = self.radii.get_or_insert_with(|| vec![0.0; self.positions.len()]);
        if radii.len() < self.positions.len() {
            radii.resize(self.positions.len(), 0.0);
        }
        radii[index] = value;
    }

    /// Per-point normals from a tangent frame (approximation, see STATUS).
    pub fn normals(&self) -> Vec<[f32; 3]> {
        let mut normals = vec![[0.0, 0.0, 1.0]; self.points_num()];
        for curve in 0..self.curves_num() {
            let start = self.offsets[curve] as usize;
            let end = self.offsets[curve + 1] as usize;
            for i in start..end {
                let prev = self.positions[i.saturating_sub(1).max(start)];
                let next = self.positions[(i + 1).min(end - 1)];
                let tangent = [next[0] - prev[0], next[1] - prev[1], next[2] - prev[2]];
                normals[i] = normal_from_tangent(tangent);
            }
        }
        normals
    }

    // -- flag-backed properties --

    fn flag_property(&self, bits: i32, bit: i32) -> bool {
        bits & bit != 0
    }
    fn set_flag_property(bits: &mut i32, bit: i32, value: bool) {
        if value {
            *bits |= bit;
        } else {
            *bits &= !bit;
        }
    }

    pub fn use_mirror_x(&self) -> bool {
        self.flag_property(self.symmetry, CURVES_SYMMETRY_X)
    }
    pub fn set_use_mirror_x(&mut self, value: bool) {
        Self::set_flag_property(&mut self.symmetry, CURVES_SYMMETRY_X, value);
        self.update_draw();
    }
    pub fn use_mirror_y(&self) -> bool {
        self.flag_property(self.symmetry, CURVES_SYMMETRY_Y)
    }
    pub fn set_use_mirror_y(&mut self, value: bool) {
        Self::set_flag_property(&mut self.symmetry, CURVES_SYMMETRY_Y, value);
        self.update_draw();
    }
    pub fn use_mirror_z(&self) -> bool {
        self.flag_property(self.symmetry, CURVES_SYMMETRY_Z)
    }
    pub fn set_use_mirror_z(&mut self, value: bool) {
        Self::set_flag_property(&mut self.symmetry, CURVES_SYMMETRY_Z, value);
        self.update_draw();
    }
    pub fn use_sculpt_collision(&self) -> bool {
        self.flag_property(self.flag, CV_SCULPT_COLLISION_ENABLED)
    }
    pub fn set_use_sculpt_collision(&mut self, value: bool) {
        Self::set_flag_property(&mut self.flag, CV_SCULPT_COLLISION_ENABLED, value);
        self.update_draw();
    }

    /// Data update: tag + notify, skipped for importer-created data.
    pub fn update_data(&mut self) {
        if self.id_users > 0 {
            self.depsgraph_tagged = true;
            self.notified = true;
        }
    }

    /// Draw-only update: notify without a depsgraph tag.
    pub fn update_draw(&mut self) {
        if self.id_users > 0 {
            self.notified = true;
        }
    }
}

fn normal_from_tangent(tangent: [f32; 3]) -> [f32; 3] {
    // Pick the axis least aligned with the tangent and orthogonalise.
    let len = (tangent[0] * tangent[0] + tangent[1] * tangent[1] + tangent[2] * tangent[2]).sqrt();
    if len <= 0.0 {
        return [0.0, 0.0, 1.0];
    }
    let t = [tangent[0] / len, tangent[1] / len, tangent[2] / len];
    let axis = if t[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    let cross = [
        t[1] * axis[2] - t[2] * axis[1],
        t[2] * axis[0] - t[0] * axis[2],
        t[0] * axis[1] - t[1] * axis[0],
    ];
    let clen = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    if clen <= 0.0 {
        [0.0, 0.0, 1.0]
    } else {
        [cross[0] / clen, cross[1] / clen, cross[2] / clen]
    }
}

/// A `CurvePoint` RNA pointer: index into the positions array.
#[derive(Debug, Clone, Copy)]
pub struct CurvePoint<'a> {
    pub curves: &'a Curves,
    pub index: usize,
}

impl CurvePoint<'_> {
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn position(&self) -> [f32; 3] {
        self.curves.point_position(self.index)
    }
    pub fn radius(&self) -> f32 {
        self.curves.point_radius(self.index)
    }
    pub fn path(&self) -> String {
        format!("points[{}]", self.index)
    }
}

/// A `CurveSlice` RNA pointer: index into the offsets array.
#[derive(Debug, Clone, Copy)]
pub struct CurveSlice<'a> {
    pub curves: &'a Curves,
    pub index: usize,
}

impl CurveSlice<'_> {
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn first_point_index(&self) -> i32 {
        self.curves.offsets[self.index]
    }
    pub fn points_length(&self) -> i32 {
        self.curves.offsets[self.index + 1] - self.curves.offsets[self.index]
    }
    pub fn point_indices(&self) -> std::ops::Range<usize> {
        let start = self.first_point_index() as usize;
        start..start + self.points_length() as usize
    }
    pub fn path(&self) -> String {
        format!("curves[{}]", self.index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collections_and_lookups() {
        let curves = Curves::from_sizes(&[3, 2]);
        assert_eq!(curves.curves_length(), 2);
        assert_eq!(curves.curve_offset_data_length(), 3);
        assert_eq!(curves.curve_offset_data_lookup(2), Some(5));
        assert_eq!(curves.curve_offset_data_lookup(3), None);
        assert_eq!(curves.curve_offset_data_lookup(-1), None);
        assert_eq!(curves.position_data_length(), 5);
        let slice = curves.curves_lookup(1).unwrap();
        assert_eq!(slice.first_point_index(), 3);
        assert_eq!(slice.points_length(), 2);
        assert_eq!(slice.path(), "curves[1]");
        assert!(curves.curves_lookup(2).is_none());
        assert_eq!(curves.points_lookup(4).unwrap().path(), "points[4]");
        assert!(curves.points_lookup(5).is_none());
    }

    #[test]
    fn radius_attribute_default_and_creation() {
        let mut curves = Curves::from_sizes(&[2]);
        assert_eq!(curves.point_radius(0), 0.0);
        curves.set_point_radius(1, 0.5);
        assert_eq!(curves.point_radius(1), 0.5);
        assert_eq!(curves.point_radius(0), 0.0);
    }

    #[test]
    fn flag_properties_and_updates() {
        let mut curves = Curves::from_sizes(&[2]);
        curves.id_users = 1;
        curves.set_use_mirror_x(true);
        assert!(curves.use_mirror_x());
        assert!(curves.notified);
        assert!(!curves.depsgraph_tagged); // draw-only update
        curves.set_use_sculpt_collision(true);
        assert!(curves.use_sculpt_collision());
        curves.update_data();
        assert!(curves.depsgraph_tagged);
    }

    #[test]
    fn normals_are_unit_length() {
        let mut curves = Curves::from_sizes(&[3]);
        curves.positions = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        for normal in curves.normals() {
            let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
            assert!((len - 1.0).abs() < 1e-6);
            assert!(normal[0].abs() < 1e-6); // perpendicular to X tangent
        }
    }

    #[test]
    fn definition_tables() {
        assert_eq!(enum_value("rna_enum_curves_type_items", "NURBS"), Some(3));
        assert_eq!(enum_value("rna_enum_curves_handle_type_items", "ALIGN"), Some(3));
        assert_eq!(enum_value("rna_enum_curve_normal_mode_items", "Z_UP"), Some(1));
        let prop = find_property("Curves", "surface_collision_distance").unwrap();
        assert_eq!(prop.subtype, "PROP_DISTANCE");
        assert_eq!(prop.range, "FLT_EPSILON, FLT_MAX");
    }
}

// Definition tables extracted from the original builder calls in this file.
pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "CurvePoint", base: "", label: "Curve Point", description: "Curve control point", sdna: "", icon: "", path_func: "rna_CurvePoint_path", flags: "" },
    StructDef { name: "FloatVectorValueReadOnly", base: "", label: "Read-Only Vector", description: "", sdna: "sdna:vec3f", icon: "", path_func: "", flags: "" },
    StructDef { name: "CurveSlice", base: "", label: "Curve Slice", description: "A single curve from a curves data-block", sdna: "", icon: "", path_func: "rna_CurveSlice_path", flags: "" },
    StructDef { name: "Curves", base: "ID", label: "Hair Curves", description: "Hair data-block for hair curves", sdna: "", icon: "ICON_CURVES_DATA", path_func: "", flags: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "CurvePoint", identifier: "position", kind: "float_array", subtype: "PROP_TRANSLATION", label: "Position", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_CurvePoint_location_get\", \"rna_CurvePoint_location_set\"", update: "\"rna_Curves_update_data\"", editable: "", struct_type: "", flags: "", args: "3, PROP_TRANSLATION" },
    PropDef { struct_name: "CurvePoint", identifier: "radius", kind: "float", subtype: "PROP_DISTANCE", label: "Radius", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_CurvePoint_radius_get\", \"rna_CurvePoint_radius_set\"", update: "\"rna_Curves_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "CurvePoint", identifier: "index", kind: "int", subtype: "PROP_UNSIGNED", label: "Index", description: "Index of this point", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_CurvePoint_index_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "PROP_UNSIGNED" },
    PropDef { struct_name: "FloatVectorValueReadOnly", identifier: "vector", kind: "float_array", subtype: "PROP_DIRECTION", label: "Vector", description: "3D vector", sdna: "sdna:x", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "false", struct_type: "", flags: "", args: "3, PROP_DIRECTION" },
    PropDef { struct_name: "CurveSlice", identifier: "points", kind: "collection", subtype: "", label: "Points", description: "Control points of the curve", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_CurveSlice_points_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_CurveSlice_points_length_get\"", update: "", editable: "", struct_type: "CurvePoint", flags: "override_ignore", args: "" },
    PropDef { struct_name: "CurveSlice", identifier: "first_point_index", kind: "int", subtype: "PROP_UNSIGNED", label: "First Point Index", description: "The index of this curve's first control point", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_CurveSlice_first_point_index_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "PROP_UNSIGNED" },
    PropDef { struct_name: "CurveSlice", identifier: "points_length", kind: "int", subtype: "PROP_UNSIGNED", label: "Number of Points", description: "Number of control points in the curve", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_CurveSlice_points_length_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "PROP_UNSIGNED" },
    PropDef { struct_name: "CurveSlice", identifier: "index", kind: "int", subtype: "PROP_UNSIGNED", label: "Index", description: "Index of this curve", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_CurveSlice_index_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "PROP_UNSIGNED" },
    PropDef { struct_name: "Curves", identifier: "curves", kind: "collection", subtype: "", label: "Curves", description: "All curves in the data-block", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curves_curves_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_Curves_curves_length\", \"rna_Curves_curves_lookup_int\"", update: "", editable: "", struct_type: "CurveSlice", flags: "override_ignore", args: "" },
    PropDef { struct_name: "Curves", identifier: "points", kind: "collection", subtype: "", label: "Points", description: "Control points of all curves", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curves_position_data_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_Curves_position_data_length\", \"rna_Curves_points_lookup_int\"", update: "", editable: "", struct_type: "CurvePoint", flags: "override_ignore", args: "" },
    PropDef { struct_name: "Curves", identifier: "position_data", kind: "collection", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curves_position_data_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_Curves_position_data_length\", \"rna_Curves_position_data_lookup_int\"", update: "\"rna_Curves_update_data\"", editable: "", struct_type: "FloatVectorAttributeValue", flags: "override_ignore", args: "" },
    PropDef { struct_name: "Curves", identifier: "curve_offset_data", kind: "collection", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curves_curve_offset_data_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_Curves_curve_offset_data_length\", \"rna_Curves_curve_offset_data_lookup_int\"", update: "\"rna_Curves_update_data\"", editable: "", struct_type: "IntAttributeValue", flags: "override_ignore", args: "" },
    PropDef { struct_name: "Curves", identifier: "normals", kind: "collection", subtype: "", label: "Normals", description: "The curve normal value at each of the curve's control points", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curves_normals_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_Curves_position_data_length\"", update: "", editable: "", struct_type: "FloatVectorValueReadOnly", flags: "override_ignore", args: "" },
    PropDef { struct_name: "Curves", identifier: "materials", kind: "collection", subtype: "", label: "Materials", description: "", sdna: "sdna:mat,totcol", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, nullptr, nullptr, nullptr, nullptr, nullptr, \"rna_IDMaterials_assign_int\"", update: "", editable: "", struct_type: "Material srna:IDMaterials", flags: "", args: "" },
    PropDef { struct_name: "Curves", identifier: "surface", kind: "pointer", subtype: "", label: "Surface", description: "Mesh object that the curves can be attached to", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, nullptr, \"rna_Mesh_object_poll\"", update: "NC_OBJECT | ND_DRAW", editable: "true", struct_type: "Object", flags: "overridable_library", args: "" },
    PropDef { struct_name: "Curves", identifier: "surface_uv_map", kind: "string", subtype: "", label: "Surface UV Map", description: "The name of the attribute on the surface mesh used to define the attachment of each curve", sdna: "sdna:surface_uv_map", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curves_update_draw\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curves", identifier: "use_mirror_x", kind: "bool", subtype: "", label: "X", description: "Enable symmetry in the X axis", sdna: "sdna:symmetry,CURVES_SYMMETRY_X", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curves_update_draw\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curves", identifier: "use_mirror_y", kind: "bool", subtype: "", label: "Y", description: "Enable symmetry in the Y axis", sdna: "sdna:symmetry,CURVES_SYMMETRY_Y", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curves_update_draw\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curves", identifier: "use_mirror_z", kind: "bool", subtype: "", label: "Z", description: "Enable symmetry in the Z axis", sdna: "sdna:symmetry,CURVES_SYMMETRY_Z", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curves_update_draw\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curves", identifier: "selection_domain", kind: "enum", subtype: "", label: "Selection Domain", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_attribute_curves_domain_items", funcs: "", update: "\"rna_Curves_update_data\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Curves", identifier: "use_sculpt_collision", kind: "bool", subtype: "", label: "Use Sculpt Collision", description: "Enable collision with the surface while sculpting", sdna: "sdna:flag,CV_SCULPT_COLLISION_ENABLED", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curves_update_draw\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Curves", identifier: "surface_collision_distance", kind: "float", subtype: "PROP_DISTANCE", label: "Collision Distance", description: "Distance to keep the curves away from the surface", sdna: "sdna:surface_collision_distance", range: "FLT_EPSILON, FLT_MAX", soft_range: "0.0, 10.0f", default_value: "", step: "0.001", precision: "", enum_items: "", funcs: "", update: "\"rna_Curves_update_draw\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("rna_enum_attribute_curves_domain_items", &[
        EnumItem { value: 0, identifier: "POINT", icon: "ICON_VERTEXSEL", name: "Point", description: "Vertex or point", kind: "item" },
        EnumItem { value: 4, identifier: "CURVE", icon: "ICON_CURVE_DATA", name: "Spline", description: "", kind: "item" },
    ]),
    ("rna_enum_curve_normal_mode_items", &[
        EnumItem { value: 0, identifier: "MINIMUM_TWIST", icon: "ICON_NONE", name: "Minimum Twist", description: "Calculate normals with the smallest twist around the curve tangent across the whole curve", kind: "item" },
        EnumItem { value: 1, identifier: "Z_UP", icon: "ICON_NONE", name: "Z Up", description: "Calculate normals perpendicular to the Z axis and the curve tangent. If a series of points is vertical, the X axis is used.", kind: "item" },
        EnumItem { value: 2, identifier: "FREE", icon: "ICON_NONE", name: "Free", description: "Use the stored custom normal attribute as the final normals", kind: "item" },
    ]),
    ("rna_enum_curves_handle_type_items", &[
        EnumItem { value: 0, identifier: "FREE", icon: "0", name: "Free", description: "The handle can be moved anywhere, and does not influence the point's other handle", kind: "item" },
        EnumItem { value: 1, identifier: "AUTO", icon: "0", name: "Auto", description: "The location is automatically calculated to be smooth", kind: "item" },
        EnumItem { value: 2, identifier: "VECTOR", icon: "0", name: "Vector", description: "The location is calculated to point to the next/previous control point", kind: "item" },
        EnumItem { value: 3, identifier: "ALIGN", icon: "0", name: "Align", description: "The location is constrained to point in the opposite direction as the other handle", kind: "item" },
    ]),
    ("rna_enum_curves_type_items", &[
        EnumItem { value: 0, identifier: "CATMULL_ROM", icon: "0", name: "Catmull Rom", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "POLY", icon: "0", name: "Poly", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "BEZIER", icon: "0", name: "Bézier", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "NURBS", icon: "0", name: "NURBS", description: "", kind: "item" },
    ]),
];
