//! Editor utilities: editors init/exit and edit flushing, space-data
//! ID remapping, edutils operator registration, region overlay draws
//! (mouse line, image metadata, render region, composition guides),
//! the modal slider widget, keyboard-grid value snapping, and the
//! unpack menu. Slider/guide/grid logic is real; drawing and Main
//! mutation are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_util.hh";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written-partial: GPU overlay drawing and Main mutation recorded as actions";

#[derive(Clone, Debug, PartialEq)]
pub enum UtilAction {
    EditorsInitForUndo,
    EditorsInit,
    EditorsExit { do_undo_system: bool },
    FlushEdits { object: Option<u64> },
    RemapSpaceId { area: u64, old_id: u64, new_id: u64 },
    RegisterOperator(&'static str),
    DrawMouseLine { from: [i32; 2], to: [i32; 2] },
    DrawImageMetadata { lines: Vec<String> },
    DrawOverlayInfoText { lines: Vec<String> },
    DrawRenderRegion { rect: [i32; 4] },
    DrawCompositionGuides { flag: i16, rect: [f32; 4], color: [f32; 4] },
    UnpackMenu { opname: String, id_name: String, folder: String },
}

#[derive(Clone, Debug, Default)]
pub struct EditorsState {
    pub initialized: bool,
    pub undo_initialized: bool,
    /// Objects with unflushed edit-mode changes.
    pub dirty_objects: Vec<u64>,
}
impl EditorsState {
    pub fn init_for_undo(&mut self) -> Vec<UtilAction> {
        if self.undo_initialized { return Vec::new(); }
        self.undo_initialized = true;
        vec![UtilAction::EditorsInitForUndo]
    }
    pub fn init(&mut self) -> Vec<UtilAction> {
        if self.initialized { return Vec::new(); }
        self.initialized = true;
        vec![UtilAction::EditorsInit]
    }
    pub fn exit(&mut self, do_undo_system: bool) -> Vec<UtilAction> {
        self.initialized = false;
        if do_undo_system { self.undo_initialized = false; }
        self.dirty_objects.clear();
        vec![UtilAction::EditorsExit { do_undo_system }]
    }
    pub fn mark_dirty(&mut self, object: u64) {
        if !self.dirty_objects.contains(&object) {
            self.dirty_objects.push(object);
        }
    }
    /// Flush one object; with `check_needs_flush` a clean object is
    /// skipped. Returns whether anything was flushed.
    pub fn flush_edits_for_object_ex(&mut self, object: u64,
                                     check_needs_flush: bool) -> (bool, Vec<UtilAction>) {
        let dirty = self.dirty_objects.contains(&object);
        if check_needs_flush && !dirty { return (false, Vec::new()); }
        self.dirty_objects.retain(|&o| o != object);
        (true, vec![UtilAction::FlushEdits { object: Some(object) }])
    }
    pub fn flush_edits_for_object(&mut self, object: u64) -> (bool, Vec<UtilAction>) {
        self.flush_edits_for_object_ex(object, true)
    }
    pub fn flush_edits_ex(&mut self, check_needs_flush: bool) -> (bool, Vec<UtilAction>) {
        if check_needs_flush && self.dirty_objects.is_empty() {
            return (false, Vec::new());
        }
        self.dirty_objects.clear();
        (true, vec![UtilAction::FlushEdits { object: None }])
    }
    pub fn flush_edits(&mut self) -> (bool, Vec<UtilAction>) {
        self.flush_edits_ex(true)
    }
}

/// Space-data ID references held by one area.
#[derive(Clone, Debug, Default)]
pub struct SpaceDataRefs {
    pub area: u64,
    pub id_refs: Vec<Option<u64>>,
}
pub fn spacedata_id_remap_single(refs: &mut SpaceDataRefs, old_id: u64,
                                 new_id: u64) -> Vec<UtilAction> {
    let mut actions = Vec::new();
    for slot in refs.id_refs.iter_mut() {
        if *slot == Some(old_id) {
            *slot = Some(new_id);
            actions.push(UtilAction::RemapSpaceId {
                area: refs.area, old_id, new_id });
        }
    }
    actions
}
pub fn spacedata_id_remap(refs: &mut SpaceDataRefs,
                          mappings: &[(u64, u64)]) -> Vec<UtilAction> {
    mappings.iter()
        .flat_map(|&(old, new)| spacedata_id_remap_single(refs, old, new))
        .collect()
}

pub const EDUTILS_OPERATORS: &[&str] = &[
    "ED_OT_undo", "ED_OT_redo", "ED_OT_undo_history",
    "SCREEN_OT_repeat_last", "SCREEN_OT_repeat_history",
];
pub fn operatortypes_edutils() -> Vec<UtilAction> {
    EDUTILS_OPERATORS.iter().map(|id| UtilAction::RegisterOperator(id)).collect()
}

pub fn region_draw_mouse_line(from: [i32; 2], to: [i32; 2]) -> UtilAction {
    UtilAction::DrawMouseLine { from, to }
}

/// Metadata overlay lines for an image buffer stand-in.
pub fn region_image_metadata_lines(filename: &str, width: i32, height: i32,
                                   channels: i32, frame: Option<i32>) -> Vec<String> {
    let mut lines = vec![
        filename.to_string(),
        format!("{width} x {height}"),
        format!("{channels} channels"),
    ];
    if let Some(frame) = frame {
        lines.push(format!("Frame {frame}"));
    }
    lines
}
pub fn region_overlay_info_text(render_size: (i32, i32), percent: i32,
                                frame: i32) -> Vec<String> {
    let w = render_size.0 * percent / 100;
    let h = render_size.1 * percent / 100;
    vec![format!("{w} x {h}"), format!("Frame {frame}")]
}
pub fn region_render_region_draw(rect: [i32; 4]) -> UtilAction {
    UtilAction::DrawRenderRegion { rect }
}

pub mod composition_guide {
    pub const CENTER: i16 = 1 << 0;
    pub const CENTER_DIAGONAL: i16 = 1 << 1;
    pub const THIRDS: i16 = 1 << 2;
    pub const GOLDEN: i16 = 1 << 3;
    pub const GOLDEN_TRIANGLE_A: i16 = 1 << 4;
    pub const GOLDEN_TRIANGLE_B: i16 = 1 << 5;
    pub const HARMONIOUS_TRIANGLE_A: i16 = 1 << 6;
    pub const HARMONIOUS_TRIANGLE_B: i16 = 1 << 7;
}

/// Guide line segments (normalized rect coords) for a flag set.
pub fn composition_guide_segments(flag: i16) -> Vec<([f32; 2], [f32; 2])> {
    use composition_guide as g;
    let mut segs = Vec::new();
    if flag & g::CENTER != 0 {
        segs.push(([0.5, 0.0], [0.5, 1.0]));
        segs.push(([0.0, 0.5], [1.0, 0.5]));
    }
    if flag & g::CENTER_DIAGONAL != 0 {
        segs.push(([0.0, 0.0], [1.0, 1.0]));
        segs.push(([0.0, 1.0], [1.0, 0.0]));
    }
    if flag & g::THIRDS != 0 {
        for t in [1.0 / 3.0, 2.0 / 3.0] {
            segs.push(([t, 0.0], [t, 1.0]));
            segs.push(([0.0, t], [1.0, t]));
        }
    }
    if flag & g::GOLDEN != 0 {
        let phi = 0.618_034_f32;
        for t in [1.0 - phi, phi] {
            segs.push(([t, 0.0], [t, 1.0]));
            segs.push(([0.0, t], [1.0, t]));
        }
    }
    if flag & g::GOLDEN_TRIANGLE_A != 0 {
        segs.push(([0.0, 0.0], [1.0, 1.0]));
    }
    if flag & g::GOLDEN_TRIANGLE_B != 0 {
        segs.push(([0.0, 1.0], [1.0, 0.0]));
    }
    if flag & g::HARMONIOUS_TRIANGLE_A != 0 {
        segs.push(([0.0, 0.0], [0.5, 1.0]));
        segs.push(([1.0, 0.0], [0.5, 1.0]));
    }
    if flag & g::HARMONIOUS_TRIANGLE_B != 0 {
        segs.push(([0.0, 1.0], [0.5, 0.0]));
        segs.push(([1.0, 1.0], [0.5, 0.0]));
    }
    segs
}
pub fn draw_composition_guides(flag: i16, rect: [f32; 4], color: [f32; 4]) -> UtilAction {
    UtilAction::DrawCompositionGuides { flag, rect, color }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SliderMode { Percent = 0, Float = 1 }

/// Modal slider (e.g. brush size / factor drag in the header).
#[derive(Clone, Debug)]
pub struct Slider {
    pub factor: f32,
    pub start_factor: f32,
    pub start_x: i32,
    pub increment_step: f32,
    pub allow_overshoot_lower: bool,
    pub allow_overshoot_upper: bool,
    pub bound_lower: f32,
    pub bound_upper: f32,
    pub allow_increments: bool,
    pub mode: SliderMode,
    pub unit: String,
    pub property_label: String,
    pub active: bool,
}
impl Default for Slider {
    fn default() -> Self {
        Self { factor: 0.0, start_factor: 0.0, start_x: 0,
            increment_step: 0.01, allow_overshoot_lower: false,
            allow_overshoot_upper: false, bound_lower: 0.0, bound_upper: 1.0,
            allow_increments: true, mode: SliderMode::Percent,
            unit: String::new(), property_label: String::new(), active: false }
    }
}
impl Slider {
    pub fn init(&mut self, event_x: i32) {
        self.start_x = event_x;
        self.start_factor = self.factor;
        self.active = true;
    }
    fn clamp_factor(&self, value: f32) -> f32 {
        let lo = if self.allow_overshoot_lower { f32::NEG_INFINITY } else { self.bound_lower };
        let hi = if self.allow_overshoot_upper { f32::INFINITY } else { self.bound_upper };
        value.clamp(lo, hi)
    }
    /// Modal update from mouse X; `pixels_per_unit` maps drag distance
    /// to factor. Returns false when the slider is not active.
    pub fn modal(&mut self, event_x: i32, pixels_per_unit: f32, snap_increment: bool) -> bool {
        if !self.active { return false; }
        let delta = (event_x - self.start_x) as f32 / pixels_per_unit.max(1.0);
        let mut value = self.start_factor + delta;
        if snap_increment && self.allow_increments && self.increment_step > 0.0 {
            value = (value / self.increment_step).round() * self.increment_step;
        }
        self.factor = self.clamp_factor(value);
        true
    }
    pub fn destroy(&mut self) { self.active = false; }
    pub fn factor_get(&self) -> f32 { self.factor }
    pub fn factor_set(&mut self, factor: f32) { self.factor = self.clamp_factor(factor); }
    pub fn increment_step_set(&mut self, step: f32) {
        self.increment_step = step.abs();
    }
    pub fn allow_overshoot_set(&mut self, lower: bool, upper: bool) {
        self.allow_overshoot_lower = lower;
        self.allow_overshoot_upper = upper;
        self.factor = self.clamp_factor(self.factor);
    }
    pub fn factor_bounds_set(&mut self, lower: f32, upper: f32) {
        self.bound_lower = lower.min(upper);
        self.bound_upper = lower.max(upper);
        self.factor = self.clamp_factor(self.factor);
    }
    pub fn allow_increments_get(&self) -> bool { self.allow_increments }
    pub fn allow_increments_set(&mut self, value: bool) { self.allow_increments = value; }
    pub fn mode_set(&mut self, mode: SliderMode) { self.mode = mode; }
    pub fn mode_get(&self) -> SliderMode { self.mode }
    pub fn unit_set(&mut self, unit: &str) { self.unit = unit.into(); }
    pub fn property_label_set(&mut self, label: &str) { self.property_label = label.into(); }
    pub fn status_string(&self) -> String {
        let value = match self.mode {
            SliderMode::Percent => format!("{:.1}%", self.factor * 100.0),
            SliderMode::Float => format!("{:.3}{}", self.factor, self.unit),
        };
        if self.property_label.is_empty() { value }
        else { format!("{}: {}", self.property_label, value) }
    }
}

/// Keyboard-grid snapping: Shift = fine, Ctrl = coarse, both = finest.
pub fn apply_keyb_grid(shift: bool, ctrl: bool, val: f32,
                       fac1: f32, fac2: f32, fac3: f32, invert: i32) -> f32 {
    let fac = if shift && ctrl { fac3 }
        else if shift { fac1 }
        else if ctrl { fac2 }
        else { return val; };
    if fac == 0.0 { return val; }
    let snapped = (val / fac).round() * fac;
    if invert != 0 && snapped == 0.0 && val != 0.0 {
        fac * val.signum()
    } else { snapped }
}

pub fn unpack_menu(opname: &str, id_name: &str, folder: &str,
                   has_packed_file: bool) -> Option<UtilAction> {
    has_packed_file.then(|| UtilAction::UnpackMenu {
        opname: opname.into(), id_name: id_name.into(), folder: folder.into() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slider_drag_and_status() {
        let mut slider = Slider::default();
        slider.property_label_set("Factor");
        slider.init(100);
        assert!(slider.modal(150, 100.0, false));
        assert!((slider.factor_get() - 0.5).abs() < 1e-6);
        assert_eq!(slider.status_string(), "Factor: 50.0%");
        slider.factor_set(2.0);
        assert_eq!(slider.factor_get(), 1.0);
        slider.allow_overshoot_set(false, true);
        slider.factor_set(2.0);
        assert_eq!(slider.factor_get(), 2.0);
    }
    #[test]
    fn flush_and_guides_and_grid() {
        let mut state = EditorsState::default();
        state.mark_dirty(3);
        assert!(state.flush_edits().0);
        assert!(!state.flush_edits().0);
        assert_eq!(composition_guide_segments(
            composition_guide::CENTER | composition_guide::THIRDS).len(), 6);
        assert_eq!(apply_keyb_grid(true, false, 0.37, 0.1, 1.0, 0.01, 0), 0.4);
        assert_eq!(apply_keyb_grid(false, false, 0.37, 0.1, 1.0, 0.01, 0), 0.37);
    }
}
