//! Shared eyedropper declarations: cursor text drawing, property
//! button under mouse, window/area lookup, color sampling entry
//! point, and the modal keymap value enums for normal and
//! colorband-point sampling.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/eyedroppers/eyedropper_intern.hh";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

/// Modal map values for most eyedropper operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum EyeModal {
    Cancel = 1,
    SampleConfirm = 2,
    SampleBegin = 3,
    SampleReset = 4,
}
impl EyeModal {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 1 => Some(Self::Cancel), 2 => Some(Self::SampleConfirm),
                  3 => Some(Self::SampleBegin), 4 => Some(Self::SampleReset), _ => None }
    }
    pub fn identifier(self) -> &'static str {
        match self { Self::Cancel => "CANCEL", Self::SampleConfirm => "SAMPLE_CONFIRM",
                     Self::SampleBegin => "SAMPLE_BEGIN", Self::SampleReset => "SAMPLE_RESET" }
    }
}

/// Modal map values for color-band point sampling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum EyeModalPoint {
    Cancel = 1,
    Sample = 2,
    Confirm = 3,
    Reset = 4,
    RemoveLast = 5,
}
impl EyeModalPoint {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v { 1 => Some(Self::Cancel), 2 => Some(Self::Sample), 3 => Some(Self::Confirm),
                  4 => Some(Self::Reset), 5 => Some(Self::RemoveLast), _ => None }
    }
    pub fn identifier(self) -> &'static str {
        match self { Self::Cancel => "CANCEL", Self::Sample => "SAMPLE_SAMPLE",
                     Self::Confirm => "SAMPLE_CONFIRM", Self::Reset => "SAMPLE_RESET",
                     Self::RemoveLast => "SAMPLE_REMOVE_LAST" }
    }
}

/// Button stand-in for property-under-mouse lookup.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Button {
    pub rna_owner: Option<String>,
    pub rna_prop: Option<String>,
    pub rect: [i32; 4],
}
impl Button {
    pub fn has_rna(&self) -> bool { self.rna_owner.is_some() && self.rna_prop.is_some() }
    pub fn contains(&self, xy: (i32, i32)) -> bool {
        xy.0 >= self.rect[0] && xy.0 <= self.rect[1] && xy.1 >= self.rect[2] && xy.1 <= self.rect[3]
    }
}

/// `eyedropper_get_property_button_under_mouse`: topmost RNA button at xy.
pub fn eyedropper_get_property_button_under_mouse<'a>(
    buttons: &'a [Button], xy: (i32, i32)) -> Option<&'a Button>
{
    let but = buttons.iter().rev().find(|b| b.contains(xy))?;
    if !but.has_rna() { return None; }
    Some(but)
}

/// Window/area stand-ins for `eyedropper_win_area_find`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowArea { pub window: String, pub area: Option<String>, pub xy: (i32, i32) }
pub fn eyedropper_win_area_find(current: &WindowArea,
                                under_cursor: Option<&WindowArea>) -> WindowArea {
    if current.area.is_some() {
        return current.clone();
    }
    match under_cursor {
        Some(found) => found.clone(),
        None => current.clone(),
    }
}

/// Recorded cursor-text draw (empty name draws nothing, upstream).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EyedropperAction {
    DrawCursorText { xy: (i32, i32), name: String },
    SampleColor { xy: (i32, i32) },
}
pub fn eyedropper_draw_cursor_text_region(xy: (i32, i32), name: &str, widget_unit: i32)
    -> Option<EyedropperAction>
{
    if name.is_empty() { return None; }
    Some(EyedropperAction::DrawCursorText {
        xy: (xy.0, xy.1 + widget_unit), name: name.to_string() })
}

/// Color sample result channel (`eyedropper_color_sample_fl`):
/// HDR-aware sampling is implemented in the color eyedropper mirror;
/// here the signature + accumulation helper shared with colorband.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorAccumulator {
    pub accum_start: bool,
    pub accum_col: [f32; 3],
    pub accum_tot: i32,
}
impl ColorAccumulator {
    pub fn begin(&mut self) {
        self.accum_start = true;
        self.accum_col = [0.0; 3];
        self.accum_tot = 0;
    }
    pub fn add(&mut self, col: [f32; 3]) -> [f32; 3] {
        for i in 0..3 { self.accum_col[i] += col[i]; }
        self.accum_tot += 1;
        self.average()
    }
    pub fn average(&self) -> [f32; 3] {
        if self.accum_tot == 0 { return [0.0; 3]; }
        let n = self.accum_tot as f32;
        [self.accum_col[0] / n, self.accum_col[1] / n, self.accum_col[2] / n]
    }
    pub fn reset(&mut self) { *self = Self::default(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modal_values() {
        assert_eq!(EyeModal::Cancel as i32, 1);
        assert_eq!(EyeModal::from_i32(4), Some(EyeModal::SampleReset));
        assert_eq!(EyeModalPoint::RemoveLast as i32, 5);
        assert_eq!(EyeModalPoint::Sample.identifier(), "SAMPLE_SAMPLE");
    }
    #[test]
    fn button_lookup_and_cursor_text() {
        let buttons = vec![
            Button { rna_owner: Some("Scene".into()), rna_prop: Some("frame".into()),
                     rect: [0, 100, 0, 20] },
            Button { rect: [0, 100, 0, 20], ..Default::default() },
        ];
        // Topmost button has no RNA -> None, even though one below does.
        assert!(eyedropper_get_property_button_under_mouse(&buttons, (50, 10)).is_none());
        assert!(eyedropper_draw_cursor_text_region((0, 0), "", 20).is_none());
        assert!(eyedropper_draw_cursor_text_region((0, 0), "Cube", 20).is_some());
    }
    #[test]
    fn accumulator_averages() {
        let mut acc = ColorAccumulator::default();
        acc.begin();
        assert_eq!(acc.add([1.0, 0.0, 0.0]), [1.0, 0.0, 0.0]);
        assert_eq!(acc.add([0.0, 1.0, 0.0]), [0.5, 0.5, 0.0]);
    }
}
