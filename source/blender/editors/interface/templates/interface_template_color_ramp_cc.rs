//! Color-ramp template: stop flip/distribute/add/remove/sort logic,
//! tools menu and layout decisions over a stand-in ColorBand.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_color_ramp.cc";
pub const ORIGINAL_LINES: u32 = 466;
pub const STATUS: &str = "written-partial: RNA binding, color-band widget drawing, undo push";

pub const MAXCOLORBAND: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode {
    Rgb,
    Hsv,
    Hsl,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CbData {
    pub pos: f32,
    pub color: [f32; 4],
}
#[derive(Clone, Debug, PartialEq)]
pub struct ColorBand {
    pub data: Vec<CbData>,
    pub cur: usize,
    pub color_mode: ColorMode,
}
impl Default for ColorBand {
    fn default() -> Self {
        Self {
            data: vec![
                CbData {
                    pos: 0.0,
                    color: [0.0, 0.0, 0.0, 1.0],
                },
                CbData {
                    pos: 1.0,
                    color: [1.0, 1.0, 1.0, 1.0],
                },
            ],
            cur: 0,
            color_mode: ColorMode::Rgb,
        }
    }
}
impl ColorBand {
    pub fn tot(&self) -> usize {
        self.data.len()
    }
    /// Evaluate the ramp at `pos` (linear RGB interpolation between
    /// stops; end colors outside the stop range).
    pub fn evaluate(&self, pos: f32) -> [f32; 4] {
        if self.data.is_empty() {
            return [0.0, 0.0, 0.0, 1.0];
        }
        if pos <= self.data[0].pos {
            return self.data[0].color;
        }
        let last = self.data[self.data.len() - 1];
        if pos >= last.pos {
            return last.color;
        }
        for pair in self.data.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if pos >= a.pos && pos <= b.pos {
                let span = b.pos - a.pos;
                let t = if span > 0.0 { (pos - a.pos) / span } else { 0.0 };
                let mut out = [0.0; 4];
                for i in 0..4 {
                    out[i] = a.color[i] + (b.color[i] - a.color[i]) * t;
                }
                return out;
            }
        }
        last.color
    }
    /// Sort stops by position, keeping `cur` on the same stop
    /// (colorband_update_cb / BKE_colorband_update_sort).
    pub fn update_sort(&mut self) {
        if self.data.is_empty() {
            self.cur = 0;
            return;
        }
        let cur_pos = self.data[self.cur.min(self.data.len() - 1)].pos;
        let cur_color = self.data[self.cur.min(self.data.len() - 1)].color;
        self.data
            .sort_by(|a, b| a.pos.partial_cmp(&b.pos).unwrap_or(std::cmp::Ordering::Equal));
        self.cur = self
            .data
            .iter()
            .position(|d| d.pos == cur_pos && d.color == cur_color)
            .unwrap_or(0);
    }
}

/// `colorband_flip`.
pub fn colorband_flip(coba: &mut ColorBand) -> &'static str {
    let tot = coba.tot();
    let mut tmp: Vec<CbData> = (0..tot).map(|a| coba.data[tot - (a + 1)]).collect();
    for (a, item) in tmp.iter_mut().enumerate() {
        item.pos = 1.0 - item.pos;
        coba.data[a] = *item;
    }
    if tot > 0 {
        coba.cur = tot - (coba.cur + 1);
    }
    "Flip Color Ramp"
}

/// `colorband_distribute`: evenly = stops span [0,1]; otherwise
/// stops start at 0 with 1/tot gaps (last stop before 1).
pub fn colorband_distribute(coba: &mut ColorBand, evenly: bool) -> Option<&'static str> {
    if coba.tot() <= 1 {
        return None;
    }
    let tot = if evenly { coba.tot() - 1 } else { coba.tot() };
    let gap = 1.0 / tot as f32;
    let mut pos = 0.0;
    for item in coba.data.iter_mut() {
        item.pos = pos;
        pos += gap;
    }
    Some(if evenly {
        "Distribute Stops Evenly"
    } else {
        "Distribute Stops from Left"
    })
}

/// Disabled-reason tooltip fields for single-stop ramps.
pub fn colorramp_disabled_tip(button_tip: &str) -> Vec<(String, bool)> {
    // (text, is_alert)
    let mut fields = Vec::new();
    if !button_tip.is_empty() {
        fields.push((format!("{button_tip}."), false));
    }
    fields.push((
        "Disabled: Color ramp only has one stop".to_string(),
        true,
    ));
    fields
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolsMenuItem {
    pub label: String,
    pub icon: String,
    pub disabled: bool,
    pub separator_before: bool,
}

/// `colorband_tools_fn` menu contents.
pub fn colorband_tools_menu(coba: &ColorBand) -> Vec<ToolsMenuItem> {
    let single = coba.tot() < 2;
    vec![
        ToolsMenuItem {
            label: "Flip Color Ramp".into(),
            icon: "ARROW_LEFTRIGHT".into(),
            disabled: false,
            separator_before: false,
        },
        ToolsMenuItem {
            label: "Distribute Stops from Left".into(),
            icon: "BLANK1".into(),
            disabled: single,
            separator_before: false,
        },
        ToolsMenuItem {
            label: "Distribute Stops Evenly".into(),
            icon: "BLANK1".into(),
            disabled: single,
            separator_before: false,
        },
        ToolsMenuItem {
            label: "Eyedropper".into(),
            icon: "EYEDROPPER".into(),
            disabled: false,
            separator_before: true,
        },
        ToolsMenuItem {
            label: "Reset Color Ramp".into(),
            icon: "LOOP_BACK".into(),
            disabled: false,
            separator_before: true,
        },
    ]
}

/// Insert a stop at `pos` with the evaluated color; false at capacity.
pub fn colorband_element_add(coba: &mut ColorBand, pos: f32) -> bool {
    if coba.tot() >= MAXCOLORBAND {
        return false;
    }
    let color = coba.evaluate(pos);
    let index = coba
        .data
        .iter()
        .position(|d| d.pos > pos)
        .unwrap_or(coba.tot());
    coba.data.insert(index, CbData { pos, color });
    coba.cur = index;
    true
}

/// `colorband_add`: new stop midway to the neighbor of the active stop.
pub fn colorband_add(coba: &mut ColorBand) -> Option<&'static str> {
    let mut pos = 0.5;
    if coba.tot() > 1 {
        if coba.cur > 0 {
            pos = (coba.data[coba.cur - 1].pos + coba.data[coba.cur].pos) * 0.5;
        } else {
            pos = (coba.data[coba.cur + 1].pos + coba.data[coba.cur].pos) * 0.5;
        }
    }
    if colorband_element_add(coba, pos) {
        Some("Add Color Ramp Stop")
    } else {
        None
    }
}

pub fn colorband_element_remove(coba: &mut ColorBand, index: usize) -> bool {
    if coba.tot() < 2 || index >= coba.tot() {
        return false;
    }
    coba.data.remove(index);
    if coba.cur >= coba.tot() {
        coba.cur = coba.tot() - 1;
    }
    true
}

/// Reset to the default black-to-white ramp (BKE_colorband_init).
pub fn colorband_reset(coba: &mut ColorBand) -> &'static str {
    *coba = ColorBand::default();
    "Reset Color Ramp"
}

#[derive(Clone, Debug, PartialEq)]
pub enum RampLayoutItem {
    AddButton,
    RemoveButton { disabled: bool },
    ToolsButton,
    Prop(String),
    ColorBandBar,
    ActiveIndex { max: i32 },
    PositionProp { slider: bool },
    ColorProp,
}

/// `colorband_buttons_layout` decisions.
pub fn colorband_buttons_layout(coba: &ColorBand, expand: bool) -> Vec<RampLayoutItem> {
    let mut items = vec![
        RampLayoutItem::AddButton,
        RampLayoutItem::RemoveButton {
            disabled: coba.tot() < 2,
        },
        RampLayoutItem::ToolsButton,
        RampLayoutItem::Prop("color_mode".into()),
    ];
    // HSV/HSL expose hue interpolation; RGB exposes interpolation.
    items.push(RampLayoutItem::Prop(
        match coba.color_mode {
            ColorMode::Hsv | ColorMode::Hsl => "hue_interpolation",
            ColorMode::Rgb => "interpolation",
        }
        .into(),
    ));
    items.push(RampLayoutItem::ColorBandBar);
    if coba.tot() > 0 {
        items.push(RampLayoutItem::ActiveIndex {
            max: (coba.tot() as i32 - 1).max(0),
        });
        items.push(RampLayoutItem::PositionProp { slider: expand });
        items.push(RampLayoutItem::ColorProp);
    }
    items
}

/// `template_color_ramp` gating: pointer prop of ColorRamp type.
pub fn template_color_ramp(
    prop_is_pointer: bool,
    is_color_ramp: bool,
    coba: &ColorBand,
    expand: bool,
    owner_editable: bool,
) -> Option<(Vec<RampLayoutItem>, bool)> {
    if !prop_is_pointer || !is_color_ramp {
        return None;
    }
    // (items, block_locked)
    Some((colorband_buttons_layout(coba, expand), !owner_editable))
}

/// `template_color_ramp_preview` sizing.
pub fn template_color_ramp_preview(
    prop_is_pointer: bool,
    is_color_ramp: bool,
    layout_width: i32,
    unit_x: i32,
) -> Option<i32> {
    if !prop_is_pointer || !is_color_ramp {
        return None;
    }
    Some(layout_width.max(unit_x))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ramp() -> ColorBand {
        ColorBand {
            data: vec![
                CbData { pos: 0.0, color: [0.0, 0.0, 0.0, 1.0] },
                CbData { pos: 0.25, color: [1.0, 0.0, 0.0, 1.0] },
                CbData { pos: 1.0, color: [1.0, 1.0, 1.0, 1.0] },
            ],
            cur: 1,
            color_mode: ColorMode::Rgb,
        }
    }
    #[test]
    fn flip_mirrors_positions_and_cur() {
        let mut coba = ramp();
        colorband_flip(&mut coba);
        assert_eq!(coba.data[0].pos, 0.0);
        assert_eq!(coba.data[1].pos, 0.75);
        assert_eq!(coba.data[2].pos, 1.0);
        assert_eq!(coba.cur, 1);
        assert_eq!(coba.data[2].color, [0.0, 0.0, 0.0, 1.0]);
    }
    #[test]
    fn distribute_modes() {
        let mut coba = ramp();
        colorband_distribute(&mut coba, true);
        assert_eq!(
            coba.data.iter().map(|d| d.pos).collect::<Vec<_>>(),
            vec![0.0, 0.5, 1.0]
        );
        colorband_distribute(&mut coba, false);
        let positions: Vec<f32> = coba.data.iter().map(|d| d.pos).collect();
        assert!((positions[2] - 2.0 / 3.0).abs() < 1e-6);
        let mut single = ColorBand::default();
        single.data.truncate(1);
        assert!(colorband_distribute(&mut single, true).is_none());
    }
    #[test]
    fn add_midway_and_evaluate() {
        let mut coba = ramp();
        coba.cur = 1;
        assert!(colorband_add(&mut coba).is_some());
        assert_eq!(coba.tot(), 4);
        assert_eq!(coba.data[coba.cur].pos, 0.125);
        assert_eq!(ramp().evaluate(0.125), [0.5, 0.0, 0.0, 1.0]);
        assert_eq!(ramp().evaluate(-1.0), [0.0, 0.0, 0.0, 1.0]);
    }
    #[test]
    fn sort_keeps_cur_stop() {
        let mut coba = ramp();
        coba.data[1].pos = 0.9;
        coba.update_sort();
        assert_eq!(coba.cur, 1); // 0.9 still middle
        coba.data[1].pos = 1.5;
        coba.update_sort();
        assert_eq!(coba.cur, 2);
    }
    #[test]
    fn layout_prop_by_mode() {
        let mut coba = ramp();
        coba.color_mode = ColorMode::Hsv;
        let items = colorband_buttons_layout(&coba, false);
        assert!(items.contains(&RampLayoutItem::Prop("hue_interpolation".into())));
        let menu = colorband_tools_menu(&coba);
        assert_eq!(menu.len(), 5);
        assert!(!menu[1].disabled);
    }
}
