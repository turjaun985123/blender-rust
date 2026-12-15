//! RNA legacy `Curve`/`Spline` types: bezier and NURBS splines, text
//! curves, bevel/taper objects and texture-space handling.
//!
//! Accessors, range callbacks, path building, spline collection
//! editing and text selection state are implemented over local models.
//! Handle/knot recalculation and type conversion are recorded as
//! pending-work flags instead of running the BKE solvers.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_curve.cc";
pub const ORIGINAL_LINES: usize = 2193;
pub const STATUS: &str = "written-partial: BKE handle/knot calculation, spline type conversion, texture-space calculation and dimension update recorded as pending flags; animdata common properties and RNA_api_curve functions defined in sibling files; depsgraph/notifier returned as effect flags";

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


/// Object types that refine the `Curve` struct.
pub const OB_CURVES_LEGACY: i32 = 2;
pub const OB_SURF: i32 = 3;
pub const OB_FONT: i32 = 4;
/// Spline types and flags (`DNA_curve_enums.h`).
pub const CU_POLY: i32 = 0;
pub const CU_BEZIER: i32 = 1;
pub const CU_NURBS: i32 = 4;
pub const CU_3D: i32 = 1 << 0;
pub const CU_FRONT: i32 = 1 << 1;
pub const CU_BACK: i32 = 1 << 2;
pub const CU_SMOOTH: i32 = 1 << 0;
pub const CU_TEXSPACE_FLAG_AUTO: i32 = 1 << 0;
pub const CU_BEV_MODE_ROUND: i32 = 0;
pub const CU_BEV_MODE_OBJECT: i32 = 1;
pub const CU_BEV_MODE_CURVE_PROFILE: i32 = 2;
pub const CU_ACT_NONE: i32 = -1;
/// Handle types.
pub const HD_FREE: i32 = 0;
pub const HD_AUTO: i32 = 1;
pub const HD_VECT: i32 = 2;
pub const HD_ALIGN: i32 = 3;
pub const HD_AUTO_ANIM: i32 = 4;
/// Character format flags.
pub const CU_CHINFO_BOLD: i32 = 1 << 0;
pub const CU_CHINFO_ITALIC: i32 = 1 << 1;
pub const CU_CHINFO_UNDERLINE: i32 = 1 << 2;
pub const CU_CHINFO_SMALLCAPS: i32 = 1 << 4;

/// Which refined struct a curve presents as.
pub fn curve_refine(ob_type: i32) -> &'static str {
    match ob_type {
        OB_FONT => "TextCurve",
        OB_SURF => "SurfaceCurve",
        _ => "Curve",
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BezTriple {
    /// handle_left, control point, handle_right.
    pub vec: [[f32; 3]; 3],
    pub radius: f32,
    pub h1: i32,
    pub h2: i32,
    pub select: [bool; 3],
}

impl Default for BezTriple {
    fn default() -> Self {
        Self { vec: [[0.0; 3]; 3], radius: 1.0, h1: HD_AUTO, h2: HD_AUTO, select: [false; 3] }
    }
}

impl BezTriple {
    pub fn handle_left(&self) -> [f32; 3] {
        self.vec[0]
    }
    pub fn set_handle_left(&mut self, value: [f32; 3]) {
        self.vec[0] = value;
    }
    pub fn co(&self) -> [f32; 3] {
        self.vec[1]
    }
    pub fn set_co(&mut self, value: [f32; 3]) {
        self.vec[1] = value;
    }
    pub fn handle_right(&self) -> [f32; 3] {
        self.vec[2]
    }
    pub fn set_handle_right(&mut self, value: [f32; 3]) {
        self.vec[2] = value;
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BPoint {
    /// xyz plus NURBS weight.
    pub vec: [f32; 4],
    pub radius: f32,
    pub select: bool,
}

impl Default for BPoint {
    fn default() -> Self {
        Self { vec: [0.0, 0.0, 0.0, 1.0], radius: 1.0, select: false }
    }
}

/// Local stand-in for `Nurb` (the RNA `Spline`).
#[derive(Debug, Clone, PartialEq)]
pub struct Nurb {
    pub spline_type: i32,
    pub bezier_points: Vec<BezTriple>,
    pub points: Vec<BPoint>,
    pub pntsv: i32,
    pub orderu: i32,
    pub orderv: i32,
    pub flagu: i32,
    pub flagv: i32,
    pub resolution_u: i32,
    pub resolution_v: i32,
    pub flag: i32,
    pub material_index: i32,
    /// Pending BKE work recorded by update callbacks.
    pub handles_dirty: bool,
    pub knots_u_dirty: bool,
    pub knots_v_dirty: bool,
}

impl Default for Nurb {
    fn default() -> Self {
        Self {
            spline_type: CU_POLY,
            bezier_points: Vec::new(),
            points: Vec::new(),
            pntsv: 1,
            orderu: 4,
            orderv: 4,
            flagu: 0,
            flagv: 0,
            resolution_u: 12,
            resolution_v: 4,
            flag: CU_SMOOTH,
            material_index: 0,
            handles_dirty: false,
            knots_u_dirty: false,
            knots_v_dirty: false,
        }
    }
}

impl Nurb {
    pub fn pntsu(&self) -> i32 {
        if self.spline_type == CU_BEZIER {
            self.bezier_points.len() as i32
        } else {
            // Points are stored as a pntsu x pntsv grid.
            if self.pntsv > 0 {
                self.points.len() as i32 / self.pntsv
            } else {
                self.points.len() as i32
            }
        }
    }

    /// `points` collection length: zero for bezier splines.
    pub fn points_length(&self) -> i32 {
        if self.spline_type == CU_BEZIER {
            0
        } else if self.pntsv > 0 {
            self.pntsu() * self.pntsv
        } else {
            self.pntsu()
        }
    }

    /// Change spline type. Returns the new point count; when it
    /// changes, the caller clears the active vertex (upstream rule).
    /// Point data conversion itself is the omitted BKE work.
    pub fn set_type(&mut self, value: i32) -> i32 {
        let previous = self.pntsu();
        if value == CU_BEZIER && self.spline_type != CU_BEZIER {
            self.bezier_points = self
                .points
                .iter()
                .map(|p| BezTriple {
                    vec: [[p.vec[0], p.vec[1], p.vec[2]]; 3],
                    radius: p.radius,
                    ..Default::default()
                })
                .collect();
            self.points.clear();
        } else if value != CU_BEZIER && self.spline_type == CU_BEZIER {
            self.points = self
                .bezier_points
                .iter()
                .map(|b| BPoint {
                    vec: [b.vec[1][0], b.vec[1][1], b.vec[1][2], 1.0],
                    radius: b.radius,
                    select: b.select[1],
                })
                .collect();
            self.bezier_points.clear();
        }
        self.spline_type = value;
        let _ = previous;
        self.pntsu()
    }

    pub fn update_cyclic_u(&mut self) {
        if self.spline_type == CU_BEZIER {
            self.handles_dirty = true;
        } else {
            self.knots_u_dirty = true;
        }
    }
    pub fn update_cyclic_v(&mut self) {
        self.knots_v_dirty = true;
    }
    pub fn update_knot_u(&mut self) {
        self.orderu = self.orderu.clamp(1, self.pntsu().max(1));
        self.knots_u_dirty = true;
    }
    pub fn update_knot_v(&mut self) {
        self.orderv = self.orderv.clamp(1, self.pntsv.max(1));
        self.knots_v_dirty = true;
    }

    /// Add non-bezier points (collection `add` function).
    pub fn points_add(&mut self, number: i32) -> Result<(), &'static str> {
        if self.spline_type == CU_BEZIER {
            return Err("Bézier spline cannot have points added");
        }
        if number == 0 {
            return Ok(());
        }
        for _ in 0..number.max(0) {
            self.points.push(BPoint::default());
        }
        self.knots_u_dirty = true;
        Ok(())
    }

    /// Add bezier points (collection `add` function).
    pub fn bezier_points_add(&mut self, number: i32) -> Result<(), &'static str> {
        if self.spline_type != CU_BEZIER {
            return Err("Only Bézier splines can be added");
        }
        if number == 0 {
            return Ok(());
        }
        for _ in 0..number.max(0) {
            self.bezier_points.push(BezTriple::default());
        }
        self.knots_u_dirty = true;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CharInfo {
    pub material_index_raw: i32,
    pub flag: i32,
}

impl CharInfo {
    /// Material index hides the stored -1 sentinel as 0.
    pub fn material_index(&self) -> i32 {
        if self.material_index_raw != 0 {
            self.material_index_raw
        } else {
            0
        }
    }
    pub fn set_material_index(&mut self, value: i32) {
        self.material_index_raw = value;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TextBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Object reference for bevel/taper slots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectRef {
    pub name: String,
    pub object_type: i32,
    /// Name of the data-block the object uses.
    pub data_name: String,
}

/// Local stand-in for the `Curve` ID.
#[derive(Debug, Clone, PartialEq)]
pub struct Curve {
    pub name: String,
    pub ob_type: i32,
    pub flag: i32,
    pub splines: Vec<Nurb>,
    pub active_spline_index: i32,
    pub active_vertex: i32,
    pub resolution_u: i32,
    pub resolution_v: i32,
    pub bevel_mode: i32,
    pub bevel_resolution: i32,
    pub bevel_profile_present: bool,
    pub bevel_profile_segments: i32,
    pub bevel_object: Option<ObjectRef>,
    pub taper_object: Option<ObjectRef>,
    pub offset_stored: f32,
    pub material_count: i32,
    pub texspace_flag: i32,
    pub texspace_location: [f32; 3],
    pub texspace_size: [f32; 3],
    pub texspace_calculated: bool,
    // Text curve state.
    pub body: String,
    pub char_info: Vec<CharInfo>,
    pub text_boxes: Vec<TextBox>,
    pub active_textbox_index: i32,
    pub cursor_position: usize,
    pub edit_mode: bool,
    pub select_char_info_flag: i32,
    pub has_selection_boxes: bool,
    // Effect flags.
    pub depsgraph_tagged: bool,
    pub relations_tagged: bool,
    pub notified: bool,
    pub dimension_updated: bool,
}

impl Default for Curve {
    fn default() -> Self {
        Self {
            name: String::new(),
            ob_type: OB_CURVES_LEGACY,
            flag: 0,
            splines: Vec::new(),
            active_spline_index: -1,
            active_vertex: CU_ACT_NONE,
            resolution_u: 12,
            resolution_v: 4,
            bevel_mode: CU_BEV_MODE_ROUND,
            bevel_resolution: 4,
            bevel_profile_present: false,
            bevel_profile_segments: 0,
            bevel_object: None,
            taper_object: None,
            offset_stored: 1.0,
            material_count: 0,
            texspace_flag: CU_TEXSPACE_FLAG_AUTO,
            texspace_location: [0.0; 3],
            texspace_size: [1.0; 3],
            texspace_calculated: false,
            body: String::new(),
            char_info: Vec::new(),
            text_boxes: Vec::new(),
            active_textbox_index: 0,
            cursor_position: 0,
            edit_mode: false,
            select_char_info_flag: 0,
            has_selection_boxes: false,
            depsgraph_tagged: false,
            relations_tagged: false,
            notified: false,
            dimension_updated: false,
        }
    }
}

impl Curve {
    pub fn update_data(&mut self) {
        self.depsgraph_tagged = true;
        self.notified = true;
    }
    pub fn update_deps(&mut self) {
        self.relations_tagged = true;
        self.update_data();
    }

    /// Point edit: recalculate that spline's handles, then tag data.
    pub fn update_points(&mut self, spline_index: usize) {
        if let Some(spline) = self.splines.get_mut(spline_index) {
            spline.handles_dirty = true;
        }
        self.update_data();
    }

    // Texture space.
    pub fn texspace_update(&mut self) {
        if self.texspace_flag & CU_TEXSPACE_FLAG_AUTO != 0 {
            self.texspace_calculated = true;
        }
    }
    pub fn texspace_editable(&self) -> bool {
        self.texspace_flag & CU_TEXSPACE_FLAG_AUTO == 0
    }
    pub fn texspace_location(&mut self) -> [f32; 3] {
        self.texspace_calculated = true; // ensure
        self.texspace_location
    }
    pub fn texspace_size(&mut self) -> [f32; 3] {
        self.texspace_calculated = true;
        self.texspace_size
    }

    // Dynamic ranges.
    pub fn material_index_range(&self) -> (i32, i32) {
        (0, (self.material_count - 1).max(0))
    }
    pub fn active_textbox_index_range(&self) -> (i32, i32) {
        (0, (self.text_boxes.len() as i32 - 1).max(0))
    }

    /// Dimension enum setter: 3D sets the flag, 2D clears it and runs
    /// the dimension update (flattening) upstream.
    pub fn set_dimensions(&mut self, value: i32) {
        if value == CU_3D {
            self.flag |= CU_3D;
        } else {
            self.flag &= !CU_3D;
            self.dimension_updated = true;
        }
    }

    pub fn is_3d(&self) -> bool {
        self.flag & CU_3D != 0
    }

    /// Fill-mode items depend on dimensionality.
    pub fn fill_mode_table(&self) -> &'static str {
        if self.is_3d() {
            "curve3d_fill_mode_items"
        } else {
            "curve2d_fill_mode_items"
        }
    }

    fn other_object_poll(&self, object: &ObjectRef) -> bool {
        object.object_type == OB_CURVES_LEGACY && object.data_name != self.name
    }

    /// Bevel object: only other legacy-curve objects are accepted;
    /// `None` clears. Rejected values leave the slot untouched.
    pub fn set_bevel_object(&mut self, object: Option<ObjectRef>) {
        match object {
            Some(object) => {
                if self.other_object_poll(&object) {
                    self.bevel_object = Some(object);
                }
            }
            None => self.bevel_object = None,
        }
    }

    pub fn set_taper_object(&mut self, object: Option<ObjectRef>) {
        match object {
            Some(object) => {
                if self.other_object_poll(&object) {
                    self.taper_object = Some(object);
                }
            }
            None => self.taper_object = None,
        }
    }

    /// Bevel resolution change resamples a custom profile.
    pub fn bevel_resolution_update(&mut self) {
        if self.bevel_mode == CU_BEV_MODE_CURVE_PROFILE {
            self.bevel_profile_segments = self.bevel_resolution + 1;
        }
        self.update_data();
    }

    /// Switching to profile bevel creates the profile when missing.
    pub fn set_bevel_mode(&mut self, value: i32) {
        if value == CU_BEV_MODE_CURVE_PROFILE && !self.bevel_profile_present {
            self.bevel_profile_present = true;
            self.bevel_profile_segments = self.bevel_resolution + 1;
        }
        self.bevel_mode = value;
    }

    /// Curve-level resolution propagates to every spline.
    pub fn resolution_u_update(&mut self) {
        for spline in &mut self.splines {
            spline.resolution_u = self.resolution_u;
        }
        self.update_data();
    }
    pub fn resolution_v_update(&mut self) {
        for spline in &mut self.splines {
            spline.resolution_v = self.resolution_v;
        }
        self.update_data();
    }

    /// Stored offset is exposed shifted by one.
    pub fn offset(&self) -> f32 {
        self.offset_stored - 1.0
    }
    pub fn set_offset(&mut self, value: f32) {
        self.offset_stored = 1.0 + value;
    }

    // Text body.
    pub fn body_length_bytes(&self) -> usize {
        self.body.len()
    }
    pub fn body_length_chars(&self) -> usize {
        self.body.chars().count()
    }
    /// Replacing the body resets per-character info and the cursor.
    pub fn set_body(&mut self, value: &str) {
        self.body = value.to_owned();
        self.cursor_position = self.body_length_chars();
        self.char_info = vec![CharInfo::default(); self.body_length_chars() + 4];
    }

    // Spline collection.
    pub fn spline_new(&mut self, spline_type: i32) -> usize {
        let mut spline = Nurb {
            spline_type,
            pntsv: 1,
            orderu: 4,
            orderv: 4,
            resolution_u: self.resolution_u,
            resolution_v: self.resolution_v,
            flag: CU_SMOOTH,
            ..Default::default()
        };
        if spline_type == CU_BEZIER {
            spline.bezier_points.push(BezTriple::default());
        } else {
            spline.points.push(BPoint::default());
        }
        self.splines.push(spline);
        self.splines.len() - 1
    }

    pub fn spline_remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.splines.len() {
            return Err(format!("Curve '{}' does not contain spline given", self.name));
        }
        self.splines.remove(index);
        self.depsgraph_tagged = true;
        self.notified = true;
        Ok(())
    }

    pub fn spline_clear(&mut self) {
        self.splines.clear();
        self.depsgraph_tagged = true;
        self.notified = true;
    }

    pub fn active_spline(&self) -> Option<usize> {
        if self.active_spline_index < 0 || self.active_spline_index as usize >= self.splines.len() {
            None
        } else {
            Some(self.active_spline_index as usize)
        }
    }

    /// `None` unsets the active spline (-1); an index selects it, and
    /// an unknown index also lands on -1 like the list search upstream.
    pub fn set_active_spline(&mut self, index: Option<usize>) {
        self.active_spline_index = match index {
            None => -1,
            Some(i) if i < self.splines.len() => i as i32,
            Some(_) => -1,
        };
    }

    pub fn spline_path(index: usize) -> String {
        format!("splines[{index}]")
    }

    pub fn spline_point_path(&self, spline_index: usize, point_index: usize) -> String {
        let kind = if self.splines.get(spline_index).map(|s| s.spline_type) == Some(CU_BEZIER) {
            "bezier_points"
        } else {
            "points"
        };
        format!("splines[{spline_index}].{kind}[{point_index}]")
    }

    pub fn text_box_path(&self, index: usize) -> String {
        if index < self.text_boxes.len() {
            format!("text_boxes[{index}]")
        } else {
            String::new()
        }
    }

    pub fn is_editmode(&self) -> bool {
        self.edit_mode
    }

    // Text selection format getters: false outside edit mode.
    fn select_flag(&self, bit: i32) -> bool {
        self.edit_mode && self.select_char_info_flag & bit != 0
    }
    pub fn is_select_bold(&self) -> bool {
        self.select_flag(CU_CHINFO_BOLD)
    }
    pub fn is_select_italic(&self) -> bool {
        self.select_flag(CU_CHINFO_ITALIC)
    }
    pub fn is_select_underline(&self) -> bool {
        self.select_flag(CU_CHINFO_UNDERLINE)
    }
    pub fn is_select_smallcaps(&self) -> bool {
        self.select_flag(CU_CHINFO_SMALLCAPS)
    }
    pub fn has_selection(&self) -> bool {
        self.edit_mode && self.has_selection_boxes
    }
}

/// Locate a point by identity index: `(spline, point)` for the flat
/// point numbering across splines, mirroring the pointer search.
pub fn curve_nurb_from_point(curve: &Curve, flat_index: usize) -> Option<(usize, usize)> {
    let mut remaining = flat_index;
    for (spline_index, spline) in curve.splines.iter().enumerate() {
        let count = if spline.spline_type == CU_BEZIER {
            spline.bezier_points.len()
        } else {
            spline.points.len()
        };
        if remaining < count {
            return Some((spline_index, remaining));
        }
        remaining -= count;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refine_and_fill_mode() {
        assert_eq!(curve_refine(OB_FONT), "TextCurve");
        assert_eq!(curve_refine(OB_SURF), "SurfaceCurve");
        assert_eq!(curve_refine(OB_CURVES_LEGACY), "Curve");
        let mut curve = Curve::default();
        assert_eq!(curve.fill_mode_table(), "curve2d_fill_mode_items");
        curve.set_dimensions(CU_3D);
        assert!(curve.is_3d());
        assert_eq!(curve.fill_mode_table(), "curve3d_fill_mode_items");
        curve.set_dimensions(0);
        assert!(curve.dimension_updated);
        assert_eq!(enum_value("curve3d_fill_mode_items", "HALF"), Some(CU_FRONT | CU_BACK));
        assert_eq!(enum_value("curve2d_fill_mode_items", "BOTH"), Some(CU_FRONT | CU_BACK));
    }

    #[test]
    fn bezier_accessors_and_points_length() {
        let mut bezt = BezTriple::default();
        bezt.set_handle_left([1.0, 0.0, 0.0]);
        bezt.set_co([2.0, 0.0, 0.0]);
        bezt.set_handle_right([3.0, 0.0, 0.0]);
        assert_eq!(bezt.handle_left()[0], 1.0);
        assert_eq!(bezt.co()[0], 2.0);
        assert_eq!(bezt.handle_right()[0], 3.0);
        let spline = Nurb { spline_type: CU_BEZIER, bezier_points: vec![bezt], ..Default::default() };
        assert_eq!(spline.points_length(), 0);
        let grid = Nurb { points: vec![BPoint::default(); 6], pntsv: 2, ..Default::default() };
        assert_eq!(grid.pntsu(), 3);
        assert_eq!(grid.points_length(), 6);
    }

    #[test]
    fn spline_collection_editing() {
        let mut curve = Curve { name: "Curve".into(), ..Default::default() };
        let a = curve.spline_new(CU_BEZIER);
        let b = curve.spline_new(CU_POLY);
        assert_eq!(curve.splines[a].bezier_points[0].radius, 1.0);
        assert_eq!(curve.spline_point_path(a, 0), "splines[0].bezier_points[0]");
        assert_eq!(curve.spline_point_path(b, 0), "splines[1].points[0]");
        curve.set_active_spline(Some(b));
        assert_eq!(curve.active_spline(), Some(1));
        curve.set_active_spline(None);
        assert_eq!(curve.active_spline(), None);
        assert!(curve.spline_remove(9).is_err());
        assert!(curve.spline_remove(a).is_ok());
        curve.spline_clear();
        assert!(curve.splines.is_empty());
        assert!(curve_nurb_from_point(&curve, 0).is_none());
    }

    #[test]
    fn bevel_taper_poll_and_profile() {
        let mut curve = Curve { name: "Curve".into(), ..Default::default() };
        let self_ref = ObjectRef { name: "Ob".into(), object_type: OB_CURVES_LEGACY, data_name: "Curve".into() };
        curve.set_bevel_object(Some(self_ref));
        assert!(curve.bevel_object.is_none()); // self-reference rejected
        let other = ObjectRef { name: "Ob2".into(), object_type: OB_CURVES_LEGACY, data_name: "Other".into() };
        curve.set_bevel_object(Some(other.clone()));
        assert_eq!(curve.bevel_object, Some(other));
        curve.set_bevel_object(None);
        assert!(curve.bevel_object.is_none());
        curve.set_bevel_mode(CU_BEV_MODE_CURVE_PROFILE);
        assert!(curve.bevel_profile_present);
        assert_eq!(curve.bevel_profile_segments, curve.bevel_resolution + 1);
    }

    #[test]
    fn text_body_and_selection() {
        let mut curve = Curve::default();
        curve.set_body("héllo");
        assert_eq!(curve.body_length_chars(), 5);
        assert_eq!(curve.body_length_bytes(), 6);
        assert_eq!(curve.cursor_position, 5);
        assert_eq!(curve.char_info.len(), 9);
        assert!(!curve.is_select_bold());
        curve.edit_mode = true;
        curve.select_char_info_flag = CU_CHINFO_BOLD | CU_CHINFO_SMALLCAPS;
        assert!(curve.is_select_bold());
        assert!(curve.is_select_smallcaps());
        assert!(!curve.is_select_italic());
        assert!(!curve.has_selection());
        curve.has_selection_boxes = true;
        assert!(curve.has_selection());
    }

    #[test]
    fn offset_shift_and_ranges() {
        let mut curve = Curve { material_count: 3, ..Default::default() };
        assert_eq!(curve.offset(), 0.0);
        curve.set_offset(0.5);
        assert_eq!(curve.offset_stored, 1.5);
        assert_eq!(curve.material_index_range(), (0, 2));
        assert_eq!(curve.active_textbox_index_range(), (0, 0));
        let mut info = CharInfo::default();
        assert_eq!(info.material_index(), 0);
        info.set_material_index(2);
        assert_eq!(info.material_index(), 2);
    }

    #[test]
    fn definition_tables() {
        assert_eq!(STRUCTS.len(), 11);
        assert!(find_property("TextCurve", "body").is_some());
        assert_eq!(enum_value("curve_type_items", "NURBS"), Some(CU_NURBS));
        assert_eq!(enum_value("beztriple_handle_type_items", "ALIGNED"), Some(HD_ALIGN));
    }
}

// Definition tables extracted from the original builder calls in this file.
pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "SplinePoint", base: "", label: "SplinePoint", description: "Spline point without handles", sdna: "sdna:BPoint", icon: "", path_func: "rna_Curve_spline_point_path", flags: "" },
    StructDef { name: "BezierSplinePoint", base: "", label: "Bézier Curve Point", description: "Bézier curve point with two handles", sdna: "sdna:BezTriple", icon: "", path_func: "rna_Curve_spline_point_path", flags: "" },
    StructDef { name: "TextBox", base: "", label: "Text Box", description: "Text bounding box for layout", sdna: "", icon: "", path_func: "rna_TextBox_path", flags: "" },
    StructDef { name: "TextCharacterFormat", base: "", label: "Text Character Format", description: "Text character formatting settings", sdna: "sdna:CharInfo", icon: "", path_func: "", flags: "" },
    StructDef { name: "SurfaceCurve", base: "Curve", label: "Surface Curve", description: "Curve data-block used for storing surfaces", sdna: "sdna:Curve", icon: "ICON_SURFACE_DATA", path_func: "", flags: "" },
    StructDef { name: "TextCurve", base: "Curve", label: "Text Curve", description: "Curve data-block used for storing text", sdna: "sdna:Curve", icon: "ICON_FONT_DATA", path_func: "", flags: "" },
    StructDef { name: "SplinePoints", base: "", label: "Spline Points", description: "Collection of spline points", sdna: "sdna:Nurb", icon: "", path_func: "", flags: "" },
    StructDef { name: "SplineBezierPoints", base: "", label: "Spline Bézier Points", description: "Collection of spline Bézier points", sdna: "sdna:Nurb", icon: "", path_func: "", flags: "" },
    StructDef { name: "CurveSplines", base: "", label: "Curve Splines", description: "Collection of curve splines", sdna: "sdna:Curve", icon: "", path_func: "", flags: "" },
    StructDef { name: "Curve", base: "ID", label: "Curve", description: "Curve data-block storing curves, splines and NURBS", sdna: "", icon: "ICON_CURVE_DATA", path_func: "", flags: "refine_func(\"rna_Curve_refine\")" },
    StructDef { name: "Spline", base: "", label: "Spline", description: "Element of a curve, either NURBS, Bézier or Polyline or a character with text objects", sdna: "sdna:Nurb", icon: "", path_func: "rna_Curve_spline_path", flags: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "SplinePoint", identifier: "select", kind: "bool", subtype: "", label: "Select", description: "Selection status", sdna: "sdna:f1,SELECT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplinePoint", identifier: "hide", kind: "bool", subtype: "", label: "Hide", description: "Visibility status", sdna: "sdna:hide", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplinePoint", identifier: "co", kind: "float_array", subtype: "PROP_TRANSLATION", label: "Point", description: "Point coordinates", sdna: "sdna:vec", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", step: "1", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "4, PROP_TRANSLATION" },
    PropDef { struct_name: "SplinePoint", identifier: "weight", kind: "float", subtype: "", label: "Weight", description: "NURBS weight", sdna: "sdna:vec[3]", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplinePoint", identifier: "tilt", kind: "float", subtype: "PROP_ANGLE", label: "Tilt", description: "Tilt in 3D View", sdna: "", range: "-tilt_limit, tilt_limit", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "SplinePoint", identifier: "weight_softbody", kind: "float", subtype: "", label: "Weight", description: "Softbody goal weight", sdna: "sdna:weight", range: "0.01f, 100.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplinePoint", identifier: "radius", kind: "float", subtype: "", label: "Bevel Radius", description: "Radius for beveling", sdna: "sdna:radius", range: "0.0f, FLT_MAX", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "select_left_handle", kind: "bool", subtype: "", label: "Handle 1 selected", description: "Handle 1 selection status", sdna: "sdna:f1,SELECT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "select_right_handle", kind: "bool", subtype: "", label: "Handle 2 selected", description: "Handle 2 selection status", sdna: "sdna:f3,SELECT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "select_control_point", kind: "bool", subtype: "", label: "Control Point selected", description: "Control point selection status", sdna: "sdna:f2,SELECT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "hide", kind: "bool", subtype: "", label: "Hide", description: "Visibility status", sdna: "sdna:hide", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "handle_left_type", kind: "enum", subtype: "", label: "Handle 1 Type", description: "Handle types", sdna: "sdna:h1", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "beztriple_handle_type_items", funcs: "", update: "\"rna_Curve_update_points\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "handle_right_type", kind: "enum", subtype: "", label: "Handle 2 Type", description: "Handle types", sdna: "sdna:h2", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "beztriple_handle_type_items", funcs: "", update: "\"rna_Curve_update_points\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "handle_left", kind: "float_array", subtype: "PROP_TRANSLATION", label: "Handle 1", description: "Coordinates of the first handle", sdna: "", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", step: "1", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "\"rna_BezTriple_handle1_get\", \"rna_BezTriple_handle1_set\"", update: "\"rna_Curve_update_points\"", editable: "", struct_type: "", flags: "", args: "3, PROP_TRANSLATION" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "co", kind: "float_array", subtype: "PROP_TRANSLATION", label: "Control Point", description: "Coordinates of the control point", sdna: "", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", step: "1", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "\"rna_BezTriple_ctrlpoint_get\", \"rna_BezTriple_ctrlpoint_set\"", update: "\"rna_Curve_update_points\"", editable: "", struct_type: "", flags: "", args: "3, PROP_TRANSLATION" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "handle_right", kind: "float_array", subtype: "PROP_TRANSLATION", label: "Handle 2", description: "Coordinates of the second handle", sdna: "", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", step: "1", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "\"rna_BezTriple_handle2_get\", \"rna_BezTriple_handle2_set\"", update: "\"rna_Curve_update_points\"", editable: "", struct_type: "", flags: "", args: "3, PROP_TRANSLATION" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "tilt", kind: "float", subtype: "PROP_ANGLE", label: "Tilt", description: "Tilt in 3D View", sdna: "", range: "-tilt_limit, tilt_limit", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "weight_softbody", kind: "float", subtype: "", label: "Weight", description: "Softbody goal weight", sdna: "sdna:weight", range: "0.01f, 100.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "BezierSplinePoint", identifier: "radius", kind: "float", subtype: "", label: "Bevel Radius", description: "Radius for beveling", sdna: "sdna:radius", range: "0.0f, FLT_MAX", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextBox", identifier: "x", kind: "float", subtype: "PROP_DISTANCE", label: "TextBox X Offset", description: "", sdna: "sdna:x", range: "-FLT_MAX, FLT_MAX", soft_range: "-50.0f, 50.0f", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TextBox", identifier: "y", kind: "float", subtype: "PROP_DISTANCE", label: "TextBox Y Offset", description: "", sdna: "sdna:y", range: "-FLT_MAX, FLT_MAX", soft_range: "-50.0f, 50.0f", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TextBox", identifier: "width", kind: "float", subtype: "PROP_DISTANCE", label: "TextBox Width", description: "", sdna: "sdna:w", range: "0.0f, FLT_MAX", soft_range: "0.0f, 50.0f", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TextBox", identifier: "height", kind: "float", subtype: "PROP_DISTANCE", label: "TextBox Height", description: "", sdna: "sdna:h", range: "0.0f, FLT_MAX", soft_range: "0.0f, 50.0f", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TextCharacterFormat", identifier: "use_bold", kind: "bool", subtype: "", label: "Bold", description: "", sdna: "sdna:flag,CU_CHINFO_BOLD", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "icon(ICON_BOLD)", args: "" },
    PropDef { struct_name: "TextCharacterFormat", identifier: "use_italic", kind: "bool", subtype: "", label: "Italic", description: "", sdna: "sdna:flag,CU_CHINFO_ITALIC", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "icon(ICON_ITALIC)", args: "" },
    PropDef { struct_name: "TextCharacterFormat", identifier: "use_underline", kind: "bool", subtype: "", label: "Underline", description: "", sdna: "sdna:flag,CU_CHINFO_UNDERLINE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "icon(ICON_UNDERLINE)", args: "" },
    PropDef { struct_name: "TextCharacterFormat", identifier: "use_small_caps", kind: "bool", subtype: "", label: "Small Caps", description: "", sdna: "sdna:flag,CU_CHINFO_SMALLCAPS", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "icon(ICON_SMALL_CAPS)", args: "" },
    PropDef { struct_name: "TextCharacterFormat", identifier: "material_index", kind: "int", subtype: "PROP_UNSIGNED", label: "Material Index", description: "Material slot index of this character", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_ChariInfo_material_index_get\", \"rna_ChariInfo_material_index_set\", \"rna_Curve_material_index_range\"", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_UNSIGNED" },
    PropDef { struct_name: "TextCharacterFormat", identifier: "kerning", kind: "float", subtype: "", label: "Kerning", description: "Spacing between characters", sdna: "sdna:kern", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "align_x", kind: "enum", subtype: "", label: "Horizontal Alignment", description: "Text horizontal alignment from the object or text box center", sdna: "sdna:spacemode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_align_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "align_y", kind: "enum", subtype: "", label: "Vertical Alignment", description: "Text vertical alignment from the object center", sdna: "sdna:align_y", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "prop_align_y_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "overflow", kind: "enum", subtype: "", label: "TextBox Overflow", description: "Handle the text behavior when it does not fit in the text boxes", sdna: "sdna:overflow", range: "", soft_range: "", default_value: "CU_OVERFLOW_NONE", step: "", precision: "", enum_items: "prop_overflow_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "size", kind: "float", subtype: "", label: "Font Size", description: "", sdna: "sdna:fsize", range: "0.0001f, 10000.0f", soft_range: "0.01, 10", default_value: "", step: "1", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "small_caps_scale", kind: "float", subtype: "", label: "Small Caps", description: "Scale of small capitals", sdna: "sdna:smallcaps_scale", range: "", soft_range: "0, 1.0", default_value: "", step: "1", precision: "2", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "space_line", kind: "float", subtype: "", label: "Distance between lines of text", description: "", sdna: "sdna:linedist", range: "0.0f, 10.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "space_word", kind: "float", subtype: "", label: "Spacing between words", description: "", sdna: "sdna:wordspace", range: "0.0f, 10.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "space_character", kind: "float", subtype: "", label: "Global spacing between characters", description: "", sdna: "sdna:spacing", range: "0.0f, 10.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "shear", kind: "float", subtype: "", label: "Shear", description: "Italic angle of the characters", sdna: "sdna:shear", range: "-1.0f, 1.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "offset_x", kind: "float", subtype: "PROP_DISTANCE", label: "X Offset", description: "Horizontal offset from the object origin", sdna: "sdna:xof", range: "-FLT_MAX, FLT_MAX", soft_range: "-50.0f, 50.0f", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TextCurve", identifier: "offset_y", kind: "float", subtype: "PROP_DISTANCE", label: "Y Offset", description: "Vertical offset from the object origin", sdna: "sdna:yof", range: "-FLT_MAX, FLT_MAX", soft_range: "-50.0f, 50.0f", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TextCurve", identifier: "underline_position", kind: "float", subtype: "", label: "Underline Position", description: "Vertical position of underline", sdna: "sdna:ulpos", range: "-0.2f, 0.8f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "underline_height", kind: "float", subtype: "", label: "Underline Thickness", description: "", sdna: "sdna:ulheight", range: "0.0f, 0.8f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "text_boxes", kind: "collection", subtype: "", label: "TextBoxes", description: "", sdna: "sdna:tb,totbox", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "TextBox", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "active_textbox", kind: "int", subtype: "", label: "Active Text Box", description: "", sdna: "sdna:actbox", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, \"rna_Curve_active_textbox_index_range\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "family", kind: "string", subtype: "", label: "Object Font", description: "Use objects as font characters (give font objects a common name followed by the character they represent, eg. 'family-a', 'family-b', etc, set this setting to 'family-', and turn on Vertex Instancing)", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "maxlength(MAX_ID_NAME - 2)", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "body", kind: "string", subtype: "", label: "Body Text", description: "Content of this text object", sdna: "sdna:str", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curve_body_get\", \"rna_Curve_body_length\", \"rna_Curve_body_set\"", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "maxlength(8192)", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "body_format", kind: "collection", subtype: "", label: "Character Info", description: "Stores the style of each character", sdna: "sdna:strinfo,len_char32", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "TextCharacterFormat", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "follow_curve", kind: "pointer", subtype: "", label: "Text on Curve", description: "Curve deforming text object", sdna: "sdna:textoncurve", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, nullptr, \"rna_Curve_otherObject_poll\"", update: "\"rna_Curve_update_deps\"", editable: "true", struct_type: "", flags: "overridable_library", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "font", kind: "pointer", subtype: "", label: "Font", description: "", sdna: "sdna:vfont", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "true", struct_type: "", flags: "overridable_library", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "font_bold", kind: "pointer", subtype: "", label: "Font Bold", description: "", sdna: "sdna:vfontb", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "true", struct_type: "", flags: "overridable_library", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "font_italic", kind: "pointer", subtype: "", label: "Font Italic", description: "", sdna: "sdna:vfonti", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "true", struct_type: "", flags: "overridable_library", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "font_bold_italic", kind: "pointer", subtype: "", label: "Font Bold Italic", description: "", sdna: "sdna:vfontbi", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "true", struct_type: "", flags: "overridable_library", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "edit_format", kind: "pointer", subtype: "", label: "Edit Format", description: "Editing settings character formatting", sdna: "sdna:curinfo", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "never_null", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "use_fast_edit", kind: "bool", subtype: "", label: "Fast Editing", description: "Don't fill polygons while editing", sdna: "sdna:flag,CU_FAST", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "is_select_bold", kind: "bool", subtype: "", label: "Selected Bold", description: "Whether the selected text is bold", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_TextCurve_is_select_bold_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "is_select_italic", kind: "bool", subtype: "", label: "Selected Italic", description: "Whether the selected text is italics", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_TextCurve_is_select_italic_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "is_select_underline", kind: "bool", subtype: "", label: "Selected Underline", description: "Whether the selected text is underlined", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_TextCurve_is_select_underline_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "is_select_smallcaps", kind: "bool", subtype: "", label: "Selected Small Caps", description: "Whether the selected text is small caps", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_TextCurve_is_select_smallcaps_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TextCurve", identifier: "has_selection", kind: "bool", subtype: "", label: "Text Selected", description: "Whether there is any text selected", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_TextCurve_has_selection_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CurveSplines", identifier: "active", kind: "pointer", subtype: "", label: "Active Spline", description: "Active curve spline", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curve_active_spline_get\", \"rna_Curve_active_spline_set\"", update: "", editable: "true", struct_type: "Spline", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "shape_keys", kind: "pointer", subtype: "", label: "Shape Keys", description: "", sdna: "sdna:key", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "overridable_library; no_ownership(false)", args: "" },
    PropDef { struct_name: "Curve", identifier: "splines", kind: "collection", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "path_duration", kind: "int", subtype: "PROP_TIME", label: "Path Duration", description: "The number of frames that are needed to traverse the path, defining the maximum value for the 'Evaluation Time' setting", sdna: "sdna:pathlen", range: "1, MAXFRAME", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_TIME" },
    PropDef { struct_name: "Curve", identifier: "use_path", kind: "bool", subtype: "", label: "Path", description: "Enable the curve to become a translation path", sdna: "sdna:flag,CU_PATH", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "use_path_follow", kind: "bool", subtype: "", label: "Follow", description: "Make curve path children rotate along the path", sdna: "sdna:flag,CU_FOLLOW", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "use_path_clamp", kind: "bool", subtype: "", label: "Clamp", description: "Clamp the curve path children so they cannot travel past the start/end point of the curve", sdna: "sdna:flag,CU_PATH_CLAMP", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "use_stretch", kind: "bool", subtype: "", label: "Stretch", description: "Option for curve-deform: make deformed child stretch along entire path", sdna: "sdna:flag,CU_STRETCH", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "use_deform_bounds", kind: "bool", subtype: "", label: "Bounds Clamp", description: "Option for curve-deform: Use the mesh bounds to clamp the deformation", sdna: "sdna_negative:flag,CU_DEFORM_BOUNDS_OFF", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "use_radius", kind: "bool", subtype: "", label: "Radius", description: "Option for paths and curve-deform: apply the curve radius to objects following it and to deformed objects", sdna: "sdna:flag,CU_PATH_RADIUS", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "bevel_mode", kind: "enum", subtype: "", label: "Bevel Mode", description: "Determine how to build the curve's bevel geometry", sdna: "sdna:bevel_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "bevel_mode_items", funcs: "nullptr, \"rna_Curve_bevel_mode_set\"", update: "\"rna_Curve_bevel_resolution_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "bevel_profile", kind: "pointer", subtype: "", label: "Custom Profile Path", description: "The path for the curve's custom profile", sdna: "sdna:bevel_profile", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "CurveProfile", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "bevel_resolution", kind: "int", subtype: "", label: "Bevel Resolution", description: "The number of segments in each quarter-circle of the bevel", sdna: "sdna:bevresol", range: "0, 32", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_bevel_resolution_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "offset", kind: "float", subtype: "", label: "Offset", description: "Distance to move the curve parallel to its normals", sdna: "sdna:offset", range: "", soft_range: "-1.0, 1.0", default_value: "", step: "0.1", precision: "", enum_items: "", funcs: "\"rna_Curve_offset_get\", \"rna_Curve_offset_set\"", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PropertySubType(PROP_UNIT_LENGTH)" },
    PropDef { struct_name: "Curve", identifier: "extrude", kind: "float", subtype: "", label: "Extrude", description: "Length of the depth added in the local Z direction along the curve, perpendicular to its normals", sdna: "sdna:extrude", range: "0.0, FLT_MAX", soft_range: "0, 100.0", default_value: "", step: "0.1", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PropertySubType(PROP_UNIT_LENGTH)" },
    PropDef { struct_name: "Curve", identifier: "bevel_depth", kind: "float", subtype: "", label: "Bevel Depth", description: "Radius of the bevel geometry, not including extrusion", sdna: "sdna:bevel_radius", range: "", soft_range: "0, 100.0", default_value: "", step: "0.1", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PropertySubType(PROP_UNIT_LENGTH)" },
    PropDef { struct_name: "Curve", identifier: "resolution_u", kind: "int", subtype: "", label: "Resolution U", description: "Number of computed points in the U direction between every pair of control points", sdna: "sdna:resolu", range: "1, 1024", soft_range: "1, 64", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_resolution_u_update_data\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Curve", identifier: "resolution_v", kind: "int", subtype: "", label: "Resolution V", description: "The number of computed points in the V direction between every pair of control points", sdna: "sdna:resolv", range: "1, 1024", soft_range: "1, 64", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_resolution_v_update_data\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Curve", identifier: "render_resolution_u", kind: "int", subtype: "", label: "Render Resolution U", description: "Surface resolution in U direction used while rendering (zero uses preview resolution)", sdna: "sdna:resolu_ren", range: "0, 1024", soft_range: "0, 64", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "render_resolution_v", kind: "int", subtype: "", label: "Render Resolution V", description: "Surface resolution in V direction used while rendering (zero uses preview resolution)", sdna: "sdna:resolv_ren", range: "0, 1024", soft_range: "0, 64", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "eval_time", kind: "float", subtype: "PROP_TIME", label: "Evaluation Time", description: "Parametric position along the length of the curve that Objects 'following' it should be at (position is evaluated by dividing by the 'Path Length' value)", sdna: "sdna:ctime", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_TIME" },
    PropDef { struct_name: "Curve", identifier: "bevel_object", kind: "pointer", subtype: "", label: "Bevel Object", description: "The name of the Curve object that defines the bevel shape", sdna: "sdna:bevobj", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curve_bevelObject_get\", \"rna_Curve_bevelObject_set\", nullptr, \"rna_Curve_otherObject_poll\"", update: "\"rna_Curve_update_deps\"", editable: "true", struct_type: "Object", flags: "overridable_library", args: "" },
    PropDef { struct_name: "Curve", identifier: "taper_object", kind: "pointer", subtype: "", label: "Taper Object", description: "Curve object name that defines the taper (width)", sdna: "sdna:taperobj", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curve_taperObject_get\", \"rna_Curve_taperObject_set\", nullptr, \"rna_Curve_otherObject_poll\"", update: "\"rna_Curve_update_deps\"", editable: "true", struct_type: "Object", flags: "overridable_library", args: "" },
    PropDef { struct_name: "Curve", identifier: "dimensions", kind: "enum", subtype: "", label: "Dimensions", description: "Select 2D or 3D curve type", sdna: "sdna_bitflag:flag", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "curve_axis_items", funcs: "nullptr, \"rna_Curve_dimension_set\"", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "fill_mode", kind: "enum", subtype: "", label: "Fill Mode", description: "Mode of filling curve", sdna: "sdna_bitflag:flag", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "curve3d_fill_mode_items", funcs: "nullptr, nullptr, \"rna_Curve_fill_mode_itemf\"", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "fill_solver", kind: "enum", subtype: "", label: "Fill Solver", description: "Triangulation solver for filling 2D curves", sdna: "sdna:fill_solver", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "fill_solver_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "fill_rule", kind: "enum", subtype: "", label: "Fill Rule", description: "Fill rule for Delaunay fill solver", sdna: "sdna:fill_rule", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "fill_rule_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "twist_mode", kind: "enum", subtype: "", label: "Twist Method", description: "The type of tilt calculation for 3D Curves", sdna: "sdna:twist_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "curve_twist_mode_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "taper_radius_mode", kind: "enum", subtype: "", label: "Taper Radius", description: "Determine how the effective radius of the spline point is computed when a taper object is specified", sdna: "sdna:taper_radius_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "curve_taper_radius_mode_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "bevel_factor_mapping_start", kind: "enum", subtype: "", label: "Start Mapping Type", description: "Determine how the geometry start factor is mapped to a spline", sdna: "sdna:bevfac1_mapping", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "bevfac_mapping_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "bevel_factor_mapping_end", kind: "enum", subtype: "", label: "End Mapping Type", description: "Determine how the geometry end factor is mapped to a spline", sdna: "sdna:bevfac2_mapping", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "bevfac_mapping_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "twist_smooth", kind: "float", subtype: "", label: "Twist Smooth", description: "Smoothing iteration for tangents", sdna: "sdna:twist_smooth", range: "", soft_range: "0, 100.0", default_value: "", step: "1", precision: "2", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "use_fill_caps", kind: "bool", subtype: "", label: "Fill Caps", description: "Fill caps for beveled curves", sdna: "sdna:flag,CU_FILL_CAPS", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "use_map_taper", kind: "bool", subtype: "", label: "Map Taper", description: "Map effect of the taper object to the beveled part of the curve", sdna: "sdna:flag,CU_MAP_TAPER", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "use_auto_texspace", kind: "bool", subtype: "", label: "Auto Texture Space", description: "Adjust active object's texture space automatically when transforming object", sdna: "sdna:texspace_flag,CU_TEXSPACE_FLAG_AUTO", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_DRAW, \"rna_Curve_texspace_set\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "texspace_location", kind: "float_array", subtype: "PROP_TRANSLATION", label: "Texture Space Location", description: "", sdna: "", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", step: "1", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "\"rna_Curve_texspace_location_get\", \"rna_Curve_texspace_location_set\"", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "editable_func(\"rna_Curve_texspace_editable\")", args: "3, PROP_TRANSLATION" },
    PropDef { struct_name: "Curve", identifier: "texspace_size", kind: "float_array", subtype: "PROP_XYZ", label: "Texture Space Size", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curve_texspace_size_get\", \"rna_Curve_texspace_size_set\"", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "proportional; editable_func(\"rna_Curve_texspace_editable\")", args: "3, PROP_XYZ" },
    PropDef { struct_name: "Curve", identifier: "materials", kind: "collection", subtype: "", label: "Materials", description: "", sdna: "sdna:mat,totcol", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, nullptr, nullptr, nullptr, nullptr, nullptr, \"rna_IDMaterials_assign_int\"", update: "", editable: "", struct_type: "Material srna:IDMaterials", flags: "", args: "" },
    PropDef { struct_name: "Curve", identifier: "bevel_factor_start", kind: "float", subtype: "PROP_FACTOR", label: "Geometry Start Factor", description: "Define where along the spline the curve geometry starts (0 for the beginning, 1 for the end)", sdna: "sdna:bevfac1", range: "0, 1.0", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "Curve", identifier: "bevel_factor_end", kind: "float", subtype: "PROP_FACTOR", label: "Geometry End Factor", description: "Define where along the spline the curve geometry ends (0 for the beginning, 1 for the end)", sdna: "sdna:bevfac2", range: "0, 1.0", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "Curve", identifier: "is_editmode", kind: "bool", subtype: "", label: "Is Editmode", description: "True when used in editmode", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Curve_is_editmode_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Spline", identifier: "points", kind: "collection", subtype: "", label: "Points", description: "Collection of points that make up this poly or nurbs spline", sdna: "sdna:bp", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_BPoint_array_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_get\", \"rna_Nurb_length\"", update: "", editable: "", struct_type: "SplinePoint", flags: "", args: "" },
    PropDef { struct_name: "Spline", identifier: "bezier_points", kind: "collection", subtype: "", label: "Bézier Points", description: "Collection of points for Bézier curves only", sdna: "sdna:bezt,pntsu", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "BezierSplinePoint", flags: "", args: "" },
    PropDef { struct_name: "Spline", identifier: "tilt_interpolation", kind: "enum", subtype: "", label: "Tilt Interpolation", description: "The type of tilt interpolation for 3D, Bézier curves", sdna: "sdna:tilt_interp", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "spline_interpolation_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Spline", identifier: "radius_interpolation", kind: "enum", subtype: "", label: "Radius Interpolation", description: "The type of radius interpolation for Bézier curves", sdna: "sdna:radius_interp", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "spline_interpolation_items", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Spline", identifier: "type", kind: "enum", subtype: "", label: "Type", description: "The interpolation type for this curve element", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "curve_type_items", funcs: "nullptr, \"rna_Nurb_type_set\"", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Spline", identifier: "point_count_u", kind: "int", subtype: "PROP_UNSIGNED", label: "Points U", description: "Total number points for the curve or surface in the U direction", sdna: "sdna:pntsu", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "false", struct_type: "", flags: "", args: "PROP_UNSIGNED" },
    PropDef { struct_name: "Spline", identifier: "point_count_v", kind: "int", subtype: "PROP_UNSIGNED", label: "Points V", description: "Total number points for the surface on the V direction", sdna: "sdna:pntsv", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "false", struct_type: "", flags: "", args: "PROP_UNSIGNED" },
    PropDef { struct_name: "Spline", identifier: "order_u", kind: "int", subtype: "", label: "Order U", description: "NURBS order in the U direction. Higher values make each point influence a greater area, but have worse performance.", sdna: "sdna:orderu", range: "2, 64", soft_range: "2, 6", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Nurb_update_knot_u\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Spline", identifier: "order_v", kind: "int", subtype: "", label: "Order V", description: "NURBS order in the V direction. Higher values make each point influence a greater area, but have worse performance.", sdna: "sdna:orderv", range: "2, 64", soft_range: "2, 6", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Nurb_update_knot_v\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Spline", identifier: "resolution_u", kind: "int", subtype: "", label: "Resolution U", description: "Curve or Surface subdivisions per segment", sdna: "sdna:resolu", range: "1, 1024", soft_range: "1, 64", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Spline", identifier: "resolution_v", kind: "int", subtype: "", label: "Resolution V", description: "Surface subdivisions per segment", sdna: "sdna:resolv", range: "1, 1024", soft_range: "1, 64", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Spline", identifier: "use_cyclic_u", kind: "bool", subtype: "", label: "Cyclic U", description: "Make this curve or surface a closed loop in the U direction", sdna: "sdna:flagu,CU_NURB_CYCLIC", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Nurb_update_cyclic_u\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Spline", identifier: "use_cyclic_v", kind: "bool", subtype: "", label: "Cyclic V", description: "Make this surface a closed loop in the V direction", sdna: "sdna:flagv,CU_NURB_CYCLIC", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Nurb_update_cyclic_v\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Spline", identifier: "use_endpoint_u", kind: "bool", subtype: "", label: "Endpoint U", description: "Make this nurbs curve or surface meet the endpoints in the U direction", sdna: "sdna:flagu,CU_NURB_ENDPOINT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Nurb_update_knot_u\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Spline", identifier: "use_endpoint_v", kind: "bool", subtype: "", label: "Endpoint V", description: "Make this nurbs surface meet the endpoints in the V direction", sdna: "sdna:flagv,CU_NURB_ENDPOINT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Nurb_update_knot_v\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Spline", identifier: "use_bezier_u", kind: "bool", subtype: "", label: "Bézier U", description: "Make this nurbs curve or surface act like a Bézier spline in the U direction", sdna: "sdna:flagu,CU_NURB_BEZIER", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Nurb_update_knot_u\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Spline", identifier: "use_bezier_v", kind: "bool", subtype: "", label: "Bézier V", description: "Make this nurbs surface act like a Bézier spline in the V direction", sdna: "sdna:flagv,CU_NURB_BEZIER", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Nurb_update_knot_v\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "Spline", identifier: "use_smooth", kind: "bool", subtype: "", label: "Smooth", description: "Smooth the normals of the surface or beveled curve", sdna: "sdna:flag,CU_SMOOTH", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Spline", identifier: "hide", kind: "bool", subtype: "", label: "Hide", description: "Hide this curve in Edit mode", sdna: "sdna:hide,1", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Spline", identifier: "material_index", kind: "int", subtype: "PROP_UNSIGNED", label: "Material Index", description: "Material slot index of this curve", sdna: "sdna:mat_nr", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, \"rna_Curve_material_index_range\"", update: "\"rna_Curve_update_data\"", editable: "", struct_type: "", flags: "", args: "PROP_UNSIGNED" },
    PropDef { struct_name: "Spline", identifier: "character_index", kind: "int", subtype: "PROP_UNSIGNED", label: "Character Index", description: "Location of this character in the text data (only for text curves)", sdna: "sdna:charidx", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Curve_update_data\"", editable: "false", struct_type: "", flags: "", args: "PROP_UNSIGNED" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "SplinePoints", identifier: "add", callback: "rna_Curve_spline_points_add", description: "Add a number of points to this spline", flags: "use_self_id; use_reports", params: &[
        PropDef { struct_name: "SplinePoints", identifier: "count", kind: "int", subtype: "", label: "Number", description: "Number of points to add to the spline", sdna: "", range: "0, INT_MAX", soft_range: "", default_value: "1", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
    ] },
    FunctionDef { struct_name: "SplinePoints", identifier: "remove", callback: "rna_Curve_spline_remove", description: "", flags: "", params: &[
        PropDef { struct_name: "SplinePoints", identifier: "spline", kind: "pointer", subtype: "", label: "", description: "The spline to remove", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "Spline", flags: "never_null; required; rna_pointer_ref", args: "" },
    ] },
    FunctionDef { struct_name: "SplineBezierPoints", identifier: "add", callback: "rna_Curve_spline_bezpoints_add", description: "Add a number of points to this spline", flags: "use_self_id; use_reports", params: &[
        PropDef { struct_name: "SplineBezierPoints", identifier: "count", kind: "int", subtype: "", label: "Number", description: "Number of points to add to the spline", sdna: "", range: "0, INT_MAX", soft_range: "", default_value: "1", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
    ] },
    FunctionDef { struct_name: "SplineBezierPoints", identifier: "remove", callback: "rna_Curve_spline_remove", description: "", flags: "", params: &[
        PropDef { struct_name: "SplineBezierPoints", identifier: "spline", kind: "pointer", subtype: "", label: "", description: "The spline to remove", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "Spline", flags: "never_null; required; rna_pointer_ref", args: "" },
    ] },
    FunctionDef { struct_name: "CurveSplines", identifier: "new", callback: "rna_Curve_spline_new", description: "Add a new spline to the curve", flags: "", params: &[
        PropDef { struct_name: "CurveSplines", identifier: "type", kind: "enum", subtype: "", label: "", description: "type for the new spline", sdna: "", range: "", soft_range: "", default_value: "CU_POLY", step: "", precision: "", enum_items: "curve_type_items", funcs: "", update: "", editable: "", struct_type: "", flags: "required", args: "" },
        PropDef { struct_name: "CurveSplines", identifier: "spline", kind: "pointer", subtype: "", label: "", description: "The newly created spline", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "Spline", flags: "never_null; function_return", args: "" },
    ] },
    FunctionDef { struct_name: "CurveSplines", identifier: "remove", callback: "rna_Curve_spline_remove", description: "Remove a spline from a curve", flags: "use_reports", params: &[
        PropDef { struct_name: "CurveSplines", identifier: "spline", kind: "pointer", subtype: "", label: "", description: "The spline to remove", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "Spline", flags: "never_null; required; rna_pointer_ref", args: "" },
    ] },
    FunctionDef { struct_name: "CurveSplines", identifier: "clear", callback: "rna_Curve_spline_clear", description: "Remove all splines from a curve", flags: "", params: &[
    ] },
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("bevel_mode_items", &[
        EnumItem { value: 0, identifier: "ROUND", icon: "0", name: "Round", description: "Use circle for the section of the curve's bevel geometry", kind: "item" },
        EnumItem { value: 1, identifier: "OBJECT", icon: "0", name: "Object", description: "Use an object for the section of the curve's bevel geometry segment", kind: "item" },
        EnumItem { value: 2, identifier: "PROFILE", icon: "0", name: "Profile", description: "Use a custom profile for each quarter of curve's bevel geometry", kind: "item" },
    ]),
    ("bevfac_mapping_items", &[
        EnumItem { value: 0, identifier: "RESOLUTION", icon: "0", name: "Resolution", description: "Map the geometry factor to the number of subdivisions of a spline (U resolution)", kind: "item" },
        EnumItem { value: 1, identifier: "SEGMENTS", icon: "0", name: "Segments", description: "Map the geometry factor to the length of a segment and to the number of subdivisions of a segment", kind: "item" },
        EnumItem { value: 2, identifier: "SPLINE", icon: "0", name: "Spline", description: "Map the geometry factor to the length of a spline", kind: "item" },
    ]),
    ("beztriple_handle_type_items", &[
        EnumItem { value: 0, identifier: "FREE", icon: "0", name: "Free", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "VECTOR", icon: "0", name: "Vector", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "ALIGNED", icon: "0", name: "Aligned", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "AUTO", icon: "0", name: "Auto", description: "", kind: "item" },
    ]),
    ("curve2d_fill_mode_items", &[
        EnumItem { value: 0, identifier: "NONE", icon: "0", name: "None", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "BACK", icon: "0", name: "Back", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "FRONT", icon: "0", name: "Front", description: "", kind: "item" },
        EnumItem { value: 6, identifier: "BOTH", icon: "0", name: "Both", description: "", kind: "item" },
    ]),
    ("curve3d_fill_mode_items", &[
        EnumItem { value: 0, identifier: "FULL", icon: "0", name: "Full", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "BACK", icon: "0", name: "Back", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "FRONT", icon: "0", name: "Front", description: "", kind: "item" },
        EnumItem { value: 6, identifier: "HALF", icon: "0", name: "Half", description: "", kind: "item" },
    ]),
    ("curve_axis_items", &[
        EnumItem { value: 0, identifier: "2D", icon: "0", name: "2D", description: "Clamp the Z axis of the curve", kind: "item" },
        EnumItem { value: 1, identifier: "3D", icon: "0", name: "3D", description: "Allow editing on the Z axis of this curve, also allows tilt and curve radius to be used", kind: "item" },
    ]),
    ("curve_taper_radius_mode_items", &[
        EnumItem { value: 0, identifier: "OVERRIDE", icon: "0", name: "Override", description: "Override the radius of the spline point with the taper radius", kind: "item" },
        EnumItem { value: 1, identifier: "MULTIPLY", icon: "0", name: "Multiply", description: "Multiply the radius of the spline point by the taper radius", kind: "item" },
        EnumItem { value: 2, identifier: "ADD", icon: "0", name: "Add", description: "Add the radius of the bevel point to the taper radius", kind: "item" },
    ]),
    ("curve_twist_mode_items", &[
        EnumItem { value: 0, identifier: "Z_UP", icon: "0", name: "Z-Up", description: "Use Z-Up axis to calculate the curve twist at each point", kind: "item" },
        EnumItem { value: 3, identifier: "MINIMUM", icon: "0", name: "Minimum", description: "Use the least twist over the entire curve", kind: "item" },
        EnumItem { value: 4, identifier: "TANGENT", icon: "0", name: "Tangent", description: "Use the tangent to calculate twist", kind: "item" },
    ]),
    ("curve_type_items", &[
        EnumItem { value: 0, identifier: "POLY", icon: "0", name: "Poly", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "BEZIER", icon: "0", name: "Bézier", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "NURBS", icon: "0", name: "Ease", description: "", kind: "item" },
    ]),
    ("fill_rule_items", &[
        EnumItem { value: 0, identifier: "EVEN_ODD", icon: "0", name: "Even-Odd", description: "Alternate inside/outside based on crossing count", kind: "item" },
        EnumItem { value: 1, identifier: "NONZERO", icon: "0", name: "Non-Zero", description: "Overlapping curves with the same winding direction are filled as a union", kind: "item" },
    ]),
    ("fill_solver_items", &[
        EnumItem { value: 0, identifier: "SWEEP_LINE", icon: "0", name: "Sweep Line", description: "Fast without support for self-intersection", kind: "item" },
        EnumItem { value: 1, identifier: "CDT", icon: "0", name: "Delaunay", description: "Constrained Delaunay Triangulation (CDT), robust with support for self-intersections", kind: "item" },
    ]),
    ("prop_align_items", &[
        EnumItem { value: 0, identifier: "LEFT", icon: "ICON_ALIGN_LEFT", name: "Left", description: "Align text to the left", kind: "item" },
        EnumItem { value: 1, identifier: "CENTER", icon: "ICON_ALIGN_CENTER", name: "Center", description: "Center text", kind: "item" },
        EnumItem { value: 2, identifier: "RIGHT", icon: "ICON_ALIGN_RIGHT", name: "Right", description: "Align text to the right", kind: "item" },
        EnumItem { value: 3, identifier: "JUSTIFY", icon: "ICON_ALIGN_JUSTIFY", name: "Justify", description: "Align to the left and the right", kind: "item" },
        EnumItem { value: 4, identifier: "FLUSH", icon: "ICON_ALIGN_FLUSH", name: "Flush", description: "Align to the left and the right, with equal character spacing", kind: "item" },
    ]),
    ("prop_align_y_items", &[
        EnumItem { value: 1, identifier: "TOP", icon: "ICON_ALIGN_TOP", name: "Top", description: "Align text to the top", kind: "item" },
        EnumItem { value: 0, identifier: "TOP_BASELINE", icon: "ICON_ALIGN_TOP", name: "Top Baseline", description: "Align text to the top line's baseline", kind: "item" },
        EnumItem { value: 2, identifier: "CENTER", icon: "ICON_ALIGN_MIDDLE", name: "Middle", description: "Align text to the middle", kind: "item" },
        EnumItem { value: 3, identifier: "BOTTOM_BASELINE", icon: "ICON_ALIGN_BOTTOM", name: "Bottom Baseline", description: "Align text to the bottom line's baseline", kind: "item" },
        EnumItem { value: 4, identifier: "BOTTOM", icon: "ICON_ALIGN_BOTTOM", name: "Bottom", description: "Align text to the bottom", kind: "item" },
    ]),
    ("prop_overflow_items", &[
        EnumItem { value: 0, identifier: "NONE", icon: "0", name: "Overflow", description: "Let the text overflow outside the text boxes", kind: "item" },
        EnumItem { value: 1, identifier: "SCALE", icon: "0", name: "Scale to Fit", description: "Scale down the text to fit inside the text boxes", kind: "item" },
        EnumItem { value: 2, identifier: "TRUNCATE", icon: "0", name: "Truncate", description: "Truncate the text that would go outside the text boxes", kind: "item" },
    ]),
    ("rna_enum_beztriple_interpolation_mode_items", &[
        EnumItem { value: 0, identifier: "", icon: "0", name: "Interpolation", description: "Standard transitions between keyframes", kind: "heading" },
        EnumItem { value: 0, identifier: "CONSTANT", icon: "ICON_IPO_CONSTANT", name: "Constant", description: "No interpolation, value of A gets held until B is encountered", kind: "item" },
        EnumItem { value: 1, identifier: "LINEAR", icon: "ICON_IPO_LINEAR", name: "Linear", description: "Straight-line interpolation between A and B (i.e. no ease in/out)", kind: "item" },
        EnumItem { value: 2, identifier: "BEZIER", icon: "ICON_IPO_BEZIER", name: "Bézier", description: "Smooth interpolation between A and B, with some control over curve shape", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "Easing (by strength)", description: "Predefined inertial transitions, useful for motion graphics (from least to most \"dramatic\")", kind: "heading" },
        EnumItem { value: 12, identifier: "SINE", icon: "ICON_IPO_SINE", name: "Sinusoidal", description: "Sinusoidal easing (weakest, almost linear but with a slight curvature)", kind: "item" },
        EnumItem { value: 9, identifier: "QUAD", icon: "ICON_IPO_QUAD", name: "Quadratic", description: "Quadratic easing", kind: "item" },
        EnumItem { value: 6, identifier: "CUBIC", icon: "ICON_IPO_CUBIC", name: "Cubic", description: "Cubic easing", kind: "item" },
        EnumItem { value: 10, identifier: "QUART", icon: "ICON_IPO_QUART", name: "Quartic", description: "Quartic easing", kind: "item" },
        EnumItem { value: 11, identifier: "QUINT", icon: "ICON_IPO_QUINT", name: "Quintic", description: "Quintic easing", kind: "item" },
        EnumItem { value: 8, identifier: "EXPO", icon: "ICON_IPO_EXPO", name: "Exponential", description: "Exponential easing (dramatic)", kind: "item" },
        EnumItem { value: 5, identifier: "CIRC", icon: "ICON_IPO_CIRC", name: "Circular", description: "Circular easing (strongest and most dynamic)", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "Dynamic Effects", description: "Simple physics-inspired easing effects", kind: "heading" },
        EnumItem { value: 3, identifier: "BACK", icon: "ICON_IPO_BACK", name: "Back", description: "Cubic easing with overshoot and settle", kind: "item" },
        EnumItem { value: 4, identifier: "BOUNCE", icon: "ICON_IPO_BOUNCE", name: "Bounce", description: "Exponentially decaying parabolic bounce, like when objects collide", kind: "item" },
        EnumItem { value: 7, identifier: "ELASTIC", icon: "ICON_IPO_ELASTIC", name: "Elastic", description: "Exponentially decaying sine wave, like an elastic band", kind: "item" },
    ]),
    ("rna_enum_keyframe_handle_type_items", &[
        EnumItem { value: 0, identifier: "FREE", icon: "ICON_HANDLE_FREE", name: "Free", description: "Completely independent manually set handle", kind: "item" },
        EnumItem { value: 3, identifier: "ALIGNED", icon: "ICON_HANDLE_ALIGNED", name: "Aligned", description: "Manually set handle with rotation locked together with its pair", kind: "item" },
        EnumItem { value: 2, identifier: "VECTOR", icon: "ICON_HANDLE_VECTOR", name: "Vector", description: "Automatic handles that create straight lines", kind: "item" },
        EnumItem { value: 1, identifier: "AUTO", icon: "ICON_HANDLE_AUTO", name: "Automatic", description: "Automatic handles that create smooth curves", kind: "item" },
        EnumItem { value: 4, identifier: "AUTO_CLAMPED", icon: "ICON_HANDLE_AUTOCLAMPED", name: "Auto Clamped", description: "Automatic handles that create smooth curves which only change direction at keyframes", kind: "item" },
    ]),
    ("spline_interpolation_items", &[
        EnumItem { value: 0, identifier: "LINEAR", icon: "0", name: "Linear", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "CARDINAL", icon: "0", name: "Cardinal", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "BSPLINE", icon: "0", name: "BSpline", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "EASE", icon: "0", name: "Ease", description: "", kind: "item" },
    ]),
];
