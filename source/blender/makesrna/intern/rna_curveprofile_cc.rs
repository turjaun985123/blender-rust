//! RNA `CurveProfile` / `CurveProfilePoint`: bevel profile path editing.
//!
//! Flag setters, selected-handle propagation, point add/remove and the
//! length-portion evaluation are implemented over a local point list.
//! The sampled segment table is rebuilt as a polyline through the
//! control points; upstream samples the Bezier segments instead.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_curveprofile.cc";
pub const ORIGINAL_LINES: usize = 297;
pub const STATUS: &str = "written-partial: BKE_curveprofile Bezier segment sampling/table and preset generation approximated by polyline sampling; WM notifier returned as an effect flag";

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


/// Point flags (`DNA_curveprofile_types.h`).
pub const PROF_SELECT: i32 = 1 << 0;
pub const PROF_H1_SELECT: i32 = 1 << 1;
pub const PROF_H2_SELECT: i32 = 1 << 2;
pub const PROF_ACTIVE: i32 = 1 << 3;
/// Profile flags.
pub const PROF_USE_CLIP: i32 = 1 << 0;
pub const PROF_SAMPLE_STRAIGHT_EDGES: i32 = 1 << 2;
pub const PROF_SAMPLE_EVEN_LENGTHS: i32 = 1 << 3;
pub const PROF_DIRTY_PRESET: i32 = 1 << 4;
/// Presets.
pub const PROF_PRESET_LINE: i32 = 0;
pub const PROF_PRESET_SUPPORTS: i32 = 1;
pub const PROF_PRESET_CORNICE: i32 = 2;
pub const PROF_PRESET_CROWN: i32 = 3;
pub const PROF_PRESET_STEPS: i32 = 4;
/// Handle types (`eBezTriple_Handle`).
pub const HD_FREE: i32 = 0;
pub const HD_AUTO: i32 = 1;
pub const HD_VECT: i32 = 2;
pub const HD_ALIGN: i32 = 3;
/// Update modes passed to the profile refresh.
pub const PROF_UPDATE_NONE: i32 = 0;
pub const PROF_UPDATE_REMOVE_DOUBLES: i32 = 1 << 0;
pub const PROF_UPDATE_CLIP: i32 = 1 << 1;

/// One control point of the profile path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveProfilePoint {
    pub x: f32,
    pub y: f32,
    pub h1: i32,
    pub h2: i32,
    pub flag: i32,
}

impl CurveProfilePoint {
    pub fn location(&self) -> [f32; 2] {
        [self.x, self.y]
    }
    pub fn select(&self) -> bool {
        self.flag & PROF_SELECT != 0
    }
    pub fn set_select(&mut self, value: bool) {
        if value {
            self.flag |= PROF_SELECT;
        } else {
            self.flag &= !PROF_SELECT;
        }
    }
}

/// Local stand-in for `CurveProfile`.
#[derive(Debug, Clone, PartialEq)]
pub struct CurveProfile {
    pub preset: i32,
    pub flag: i32,
    pub points: Vec<CurveProfilePoint>,
    /// Sampled segment points; empty until `initialize` builds the table.
    pub segments: Vec<CurveProfilePoint>,
    pub table_initialized: bool,
    /// Last update mode requested, for inspection.
    pub last_update: i32,
    /// Set where upstream posts a geometry notifier.
    pub notify_geometry: bool,
}

impl Default for CurveProfile {
    fn default() -> Self {
        Self {
            preset: PROF_PRESET_LINE,
            flag: PROF_USE_CLIP,
            points: vec![
                CurveProfilePoint { x: 0.0, y: 0.0, h1: HD_AUTO, h2: HD_AUTO, flag: 0 },
                CurveProfilePoint { x: 1.0, y: 1.0, h1: HD_AUTO, h2: HD_AUTO, flag: 0 },
            ],
            segments: Vec::new(),
            table_initialized: false,
            last_update: PROF_UPDATE_NONE,
            notify_geometry: false,
        }
    }
}

impl CurveProfile {
    fn set_flag(&mut self, bit: i32, value: bool, update: i32) {
        if value {
            self.flag |= bit;
        } else {
            self.flag &= !bit;
        }
        self.update_with(update);
    }

    pub fn use_clip(&self) -> bool {
        self.flag & PROF_USE_CLIP != 0
    }
    /// `use_clip` setter: toggling clipping refreshes with clip update.
    pub fn set_use_clip(&mut self, value: bool) {
        self.set_flag(PROF_USE_CLIP, value, PROF_UPDATE_CLIP);
    }
    pub fn use_sample_straight_edges(&self) -> bool {
        self.flag & PROF_SAMPLE_STRAIGHT_EDGES != 0
    }
    pub fn set_use_sample_straight_edges(&mut self, value: bool) {
        self.set_flag(PROF_SAMPLE_STRAIGHT_EDGES, value, PROF_UPDATE_NONE);
    }
    pub fn use_sample_even_lengths(&self) -> bool {
        self.flag & PROF_SAMPLE_EVEN_LENGTHS != 0
    }
    pub fn set_use_sample_even_lengths(&mut self, value: bool) {
        self.set_flag(PROF_SAMPLE_EVEN_LENGTHS, value, PROF_UPDATE_NONE);
    }

    /// Setting either handle type on a point applies to both handles of
    /// every selected point (the upstream fast path for multi-select).
    pub fn set_selected_handle_type(&mut self, value: i32) {
        for point in &mut self.points {
            if point.select() {
                point.h1 = value;
                point.h2 = value;
            }
        }
        self.update_with(PROF_UPDATE_NONE);
        self.notify_geometry = true;
    }

    /// Insert a point, keeping the path sorted by x; returns its index.
    pub fn add_point(&mut self, x: f32, y: f32) -> usize {
        let point = CurveProfilePoint { x, y, h1: HD_AUTO, h2: HD_AUTO, flag: 0 };
        let index = self.points.iter().position(|p| p.x > x).unwrap_or(self.points.len());
        self.points.insert(index, point);
        index
    }

    /// Remove by index. The last two points are kept, matching the
    /// upstream refusal reported as "Unable to remove path point".
    pub fn remove_point(&mut self, index: usize) -> Result<(), &'static str> {
        if index >= self.points.len() || self.points.len() <= 2 {
            return Err("Unable to remove path point");
        }
        self.points.remove(index);
        Ok(())
    }

    /// Build the segment table with `segments_len` samples along the path.
    pub fn initialize(&mut self, segments_len: i32) {
        let count = segments_len.clamp(1, 1000) as usize;
        self.segments = (0..count)
            .map(|i| {
                let portion = if count == 1 { 0.0 } else { i as f32 / (count - 1) as f32 };
                let [x, y] = self.evaluate_portion(portion);
                CurveProfilePoint { x, y, h1: HD_AUTO, h2: HD_AUTO, flag: 0 }
            })
            .collect();
        self.table_initialized = true;
    }

    /// Refresh: optionally drop duplicate points and clip into the unit
    /// square, then resample if a table exists.
    pub fn update_with(&mut self, mode: i32) {
        self.last_update = mode;
        if mode & PROF_UPDATE_REMOVE_DOUBLES != 0 {
            self.points.dedup_by(|a, b| (a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6);
        }
        if mode & PROF_UPDATE_CLIP != 0 && self.use_clip() {
            for point in &mut self.points {
                point.x = point.x.clamp(0.0, 1.0);
                point.y = point.y.clamp(0.0, 1.0);
            }
        }
        if self.table_initialized {
            let count = self.segments.len() as i32;
            self.initialize(count);
        }
    }

    /// The `update()` RNA function: remove doubles and clip.
    pub fn update(&mut self) {
        self.update_with(PROF_UPDATE_REMOVE_DOUBLES | PROF_UPDATE_CLIP);
    }

    /// Reset the view grid to the clipping size: points are re-clipped.
    pub fn reset_view(&mut self) {
        self.update_with(PROF_UPDATE_CLIP);
    }

    fn evaluate_portion(&self, portion: f32) -> [f32; 2] {
        if self.points.is_empty() {
            return [0.0, 0.0];
        }
        let mut lengths = Vec::with_capacity(self.points.len().saturating_sub(1));
        let mut total = 0.0f32;
        for pair in self.points.windows(2) {
            let dx = pair[1].x - pair[0].x;
            let dy = pair[1].y - pair[0].y;
            let len = (dx * dx + dy * dy).sqrt();
            lengths.push(len);
            total += len;
        }
        if total <= 0.0 {
            return self.points[0].location();
        }
        let mut target = portion.clamp(0.0, 1.0) * total;
        for (i, len) in lengths.iter().enumerate() {
            if target <= *len || i + 1 == lengths.len() {
                let t = if *len > 0.0 { (target / len).clamp(0.0, 1.0) } else { 0.0 };
                let a = &self.points[i];
                let b = &self.points[i + 1];
                return [a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t];
            }
            target -= len;
        }
        self.points[self.points.len() - 1].location()
    }

    /// `evaluate(length_portion)`: errors when the table is missing,
    /// but still returns the evaluated location, as upstream does.
    pub fn evaluate(&self, length_portion: f32) -> Result<[f32; 2], &'static str> {
        let location = self.evaluate_portion(length_portion);
        if !self.table_initialized {
            return Err("CurveProfile table not initialized, call initialize()");
        }
        Ok(location)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_setters_track_update_mode() {
        let mut p = CurveProfile::default();
        assert!(p.use_clip());
        p.set_use_clip(false);
        assert!(!p.use_clip());
        assert_eq!(p.last_update, PROF_UPDATE_CLIP);
        p.set_use_sample_even_lengths(true);
        assert!(p.use_sample_even_lengths());
        assert_eq!(p.last_update, PROF_UPDATE_NONE);
    }

    #[test]
    fn handle_type_applies_to_selected_only() {
        let mut p = CurveProfile::default();
        p.points[0].set_select(true);
        p.set_selected_handle_type(HD_VECT);
        assert_eq!((p.points[0].h1, p.points[0].h2), (HD_VECT, HD_VECT));
        assert_eq!(p.points[1].h1, HD_AUTO);
        assert!(p.notify_geometry);
    }

    #[test]
    fn add_remove_and_evaluate() {
        let mut p = CurveProfile::default();
        assert_eq!(p.evaluate(0.5).unwrap_err(), "CurveProfile table not initialized, call initialize()");
        let idx = p.add_point(0.5, 0.25);
        assert_eq!(idx, 1);
        p.initialize(5);
        assert_eq!(p.segments.len(), 5);
        assert_eq!(p.evaluate(0.0).unwrap(), [0.0, 0.0]);
        assert_eq!(p.evaluate(1.0).unwrap(), [1.0, 1.0]);
        assert!(p.remove_point(idx).is_ok());
        assert!(p.remove_point(0).is_err()); // only two points left
    }

    #[test]
    fn definition_tables() {
        assert_eq!(enum_value("prop_handle_type_items", "VECTOR"), Some(HD_VECT));
        assert_eq!(enum_value("rna_enum_curveprofile_preset_items", "STEPS"), Some(4));
        let prop = find_property("CurveProfile", "use_clip").unwrap();
        assert_eq!(prop.sdna, "sdna:flag,PROF_USE_CLIP");
        assert!(FUNCTIONS.iter().any(|f| f.identifier == "evaluate"));
    }
}

// Definition tables extracted from the original builder calls in this file.
pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "CurveProfilePoint", base: "", label: "CurveProfilePoint", description: "Point of a path used to define a profile", sdna: "", icon: "", path_func: "", flags: "" },
    StructDef { name: "CurveProfilePoints", base: "", label: "Profile Point", description: "Collection of Profile Points", sdna: "sdna:CurveProfile", icon: "", path_func: "", flags: "" },
    StructDef { name: "CurveProfile", base: "", label: "CurveProfile", description: "Profile Path editor used to build a profile path", sdna: "", icon: "", path_func: "", flags: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "CurveProfilePoint", identifier: "location", kind: "float_array", subtype: "PROP_XYZ", label: "Location", description: "X/Y coordinates of the path point", sdna: "sdna:x", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "2, PROP_XYZ" },
    PropDef { struct_name: "CurveProfilePoint", identifier: "handle_type_1", kind: "enum", subtype: "", label: "First Handle Type", description: "Path interpolation at this point", sdna: "sdna:h1", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_handle_type_items", funcs: "nullptr, \"rna_CurveProfilePoint_handle_type_set\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveProfilePoint", identifier: "handle_type_2", kind: "enum", subtype: "", label: "Second Handle Type", description: "Path interpolation at this point", sdna: "sdna:h2", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_handle_type_items", funcs: "nullptr, \"rna_CurveProfilePoint_handle_type_set\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveProfilePoint", identifier: "select", kind: "bool", subtype: "", label: "Select", description: "Selection state of the path point", sdna: "sdna:flag,PROF_SELECT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveProfile", identifier: "preset", kind: "enum", subtype: "", label: "Preset", description: "", sdna: "sdna:preset", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_curveprofile_preset_items", funcs: "", update: "", editable: "", struct_type: "", flags: "translation_context(BLT_I18NCONTEXT_ID_MESH)", args: "" },
    PropDef { struct_name: "CurveProfile", identifier: "use_clip", kind: "bool", subtype: "", label: "Clip", description: "Force the path view to fit a defined boundary", sdna: "sdna:flag,PROF_USE_CLIP", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_CurveProfile_clip_set\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveProfile", identifier: "use_sample_straight_edges", kind: "bool", subtype: "", label: "Sample Straight Edges", description: "Sample edges with vector handles", sdna: "sdna:flag,PROF_SAMPLE_STRAIGHT_EDGES", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_CurveProfile_sample_straight_set\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveProfile", identifier: "use_sample_even_lengths", kind: "bool", subtype: "", label: "Sample Even Lengths", description: "Sample edges with even lengths", sdna: "sdna:flag,PROF_SAMPLE_EVEN_LENGTHS", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_CurveProfile_sample_even_set\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveProfile", identifier: "points", kind: "collection", subtype: "", label: "Points", description: "Profile control points", sdna: "sdna:path,path_len", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "CurveProfilePoint", flags: "", args: "" },
    PropDef { struct_name: "CurveProfile", identifier: "segments", kind: "collection", subtype: "", label: "Segments", description: "Segments sampled from control points", sdna: "sdna:segments,segments_len", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "CurveProfilePoint", flags: "", args: "" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "CurveProfilePoints", identifier: "add", callback: "BKE_curveprofile_insert", description: "Add point to the profile", flags: "", params: &[
        PropDef { struct_name: "CurveProfilePoints", identifier: "x", kind: "float", subtype: "", label: "X Position", description: "X Position for new point", sdna: "", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
        PropDef { struct_name: "CurveProfilePoints", identifier: "y", kind: "float", subtype: "", label: "Y Position", description: "Y Position for new point", sdna: "", range: "-FLT_MAX, FLT_MAX", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
        PropDef { struct_name: "CurveProfilePoints", identifier: "point", kind: "pointer", subtype: "", label: "", description: "New point", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "CurveProfilePoint", flags: "function_return", args: "" },
    ] },
    FunctionDef { struct_name: "CurveProfilePoints", identifier: "remove", callback: "rna_CurveProfile_remove_point", description: "Delete point from the profile", flags: "use_reports", params: &[
        PropDef { struct_name: "CurveProfilePoints", identifier: "point", kind: "pointer", subtype: "", label: "", description: "Point to remove", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "CurveProfilePoint", flags: "never_null; required; rna_pointer_ref", args: "" },
    ] },
    FunctionDef { struct_name: "CurveProfile", identifier: "update", callback: "rna_CurveProfile_update", description: "Refresh internal data, remove doubles and clip points", flags: "", params: &[
    ] },
    FunctionDef { struct_name: "CurveProfile", identifier: "reset_view", callback: "BKE_curveprofile_reset_view", description: "Reset the curve profile grid to its clipping size", flags: "", params: &[
    ] },
    FunctionDef { struct_name: "CurveProfile", identifier: "initialize", callback: "rna_CurveProfile_initialize", description: "Set the number of display segments and fill tables", flags: "", params: &[
        PropDef { struct_name: "CurveProfile", identifier: "totsegments", kind: "int", subtype: "", label: "", description: "The number of segment values to initialize the segments table with", sdna: "", range: "1, 1000", soft_range: "1, 100", default_value: "1", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
    ] },
    FunctionDef { struct_name: "CurveProfile", identifier: "evaluate", callback: "rna_CurveProfile_evaluate", description: "Evaluate the at the given portion of the path length", flags: "use_reports", params: &[
        PropDef { struct_name: "CurveProfile", identifier: "length_portion", kind: "float", subtype: "", label: "Length Portion", description: "Portion of the path length to travel before evaluation", sdna: "", range: "0.0f, 1.0f", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
        PropDef { struct_name: "CurveProfile", identifier: "location", kind: "float_array", subtype: "PROP_XYZ", label: "Location", description: "The location at the given portion of the profile", sdna: "", range: "-100.0f, 100.0f", soft_range: "", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "function_output", args: "2, PROP_XYZ" },
    ] },
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("prop_handle_type_items", &[
        EnumItem { value: 1, identifier: "AUTO", icon: "ICON_HANDLE_AUTO", name: "Auto Handle", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "VECTOR", icon: "ICON_HANDLE_VECTOR", name: "Vector Handle", description: "", kind: "item" },
        EnumItem { value: 0, identifier: "FREE", icon: "ICON_HANDLE_FREE", name: "Free Handle", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "ALIGN", icon: "ICON_HANDLE_ALIGNED", name: "Aligned Free Handles", description: "", kind: "item" },
    ]),
    ("rna_enum_curveprofile_preset_items", &[
        EnumItem { value: 0, identifier: "LINE", icon: "0", name: "Line", description: "Default", kind: "item" },
        EnumItem { value: 1, identifier: "SUPPORTS", icon: "0", name: "Support Loops", description: "Loops on each side of the profile", kind: "item" },
        EnumItem { value: 2, identifier: "CORNICE", icon: "0", name: "Cornice Molding", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "CROWN", icon: "0", name: "Crown Molding", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "STEPS", icon: "0", name: "Steps", description: "A number of steps defined by the segments", kind: "item" },
    ]),
];
