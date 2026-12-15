//! Curve-mapping template: zoom/clip geometry, channel selection,
//! tools/preset menus, handle-type and point-edit decisions over a
//! stand-in CurveMapping.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_curve_mapping.cc";
pub const ORIGINAL_LINES: u32 = 956;
pub const STATUS: &str =
    "written-partial: curve widget drawing, RNA binding, BKE curve evaluation table";

pub const CUMA_DO_CLIP: i32 = 1 << 0;
pub const CUMA_EXTEND_EXTRAPOLATE: i32 = 1 << 1;
pub const CUMA_USE_WRAPPING: i32 = 1 << 2;
pub const CURVE_ZOOM_MAX: f32 = 0.05;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}
impl RectF {
    pub fn size_x(&self) -> f32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> f32 {
        self.ymax - self.ymin
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType {
    Auto,
    Vector,
    AutoClamped,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CurveMapPoint {
    pub x: f32,
    pub y: f32,
    pub handle: HandleType,
    pub selected: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMap {
    pub points: Vec<CurveMapPoint>,
    pub active: usize,
}
impl Default for CurveMap {
    fn default() -> Self {
        Self {
            points: vec![
                CurveMapPoint {
                    x: 0.0,
                    y: 0.0,
                    handle: HandleType::Auto,
                    selected: false,
                },
                CurveMapPoint {
                    x: 1.0,
                    y: 1.0,
                    handle: HandleType::Auto,
                    selected: false,
                },
            ],
            active: 0,
        }
    }
}
impl CurveMap {
    /// Piecewise-linear evaluation (BKE table stand-in).
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.is_empty() {
            return x;
        }
        if x <= self.points[0].x {
            return self.points[0].y;
        }
        let last = self.points[self.points.len() - 1];
        if x >= last.x {
            return last.y;
        }
        for pair in self.points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if x >= a.x && x <= b.x {
                let span = b.x - a.x;
                let t = if span > 0.0 { (x - a.x) / span } else { 0.0 };
                return a.y + (b.y - a.y) * t;
            }
        }
        last.y
    }
    pub fn selected_count(&self) -> usize {
        self.points.iter().filter(|p| p.selected).count()
    }
    pub fn delete_selected(&mut self) -> usize {
        let before = self.points.len();
        self.points.retain(|p| !p.selected);
        if self.active >= self.points.len() && !self.points.is_empty() {
            self.active = self.points.len() - 1;
        }
        before - self.points.len()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurvePreset {
    Line,
    Smooth,
    Round,
    Root,
    Sharp,
    Max,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlopeType {
    Positive,
    Negative,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Standard,
    Filmlike,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurveMapping {
    pub flag: i32,
    pub curr: RectF,
    pub clipr: RectF,
    pub cm: Vec<CurveMap>,
    pub cur: usize,
    pub preset: CurvePreset,
    pub tone: Tone,
    pub black_level: [f32; 3],
    pub white_level: [f32; 3],
}
impl Default for CurveMapping {
    fn default() -> Self {
        Self {
            flag: CUMA_DO_CLIP,
            curr: RectF {
                xmin: 0.0,
                xmax: 1.0,
                ymin: 0.0,
                ymax: 1.0,
            },
            clipr: RectF {
                xmin: 0.0,
                xmax: 1.0,
                ymin: 0.0,
                ymax: 1.0,
            },
            cm: vec![CurveMap::default(); 4],
            cur: 0,
            preset: CurvePreset::Line,
            tone: Tone::Standard,
            black_level: [0.0; 3],
            white_level: [1.0; 3],
        }
    }
}

pub fn curvemap_can_zoom_out(cumap: &CurveMapping) -> bool {
    cumap.flag & CUMA_DO_CLIP == 0 || cumap.curr.size_x() < cumap.clipr.size_x()
}
pub fn curvemap_can_zoom_in(cumap: &CurveMapping) -> bool {
    cumap.flag & CUMA_DO_CLIP == 0
        || cumap.curr.size_x() > CURVE_ZOOM_MAX * cumap.clipr.size_x()
}

/// `curvemap_zoom`: scale view about its center, snap-clamp to clip.
pub fn curvemap_zoom(cumap: &mut CurveMapping, scale: f32) {
    let offset_x = cumap.curr.size_x() * 0.5 * (scale - 1.0);
    let offset_y = cumap.curr.size_y() * 0.5 * (scale - 1.0);
    let mut bounds = RectF {
        xmin: cumap.curr.xmin - offset_x,
        xmax: cumap.curr.xmax + offset_x,
        ymin: cumap.curr.ymin - offset_y,
        ymax: cumap.curr.ymax + offset_y,
    };
    if cumap.flag & CUMA_DO_CLIP != 0 {
        let clip = cumap.clipr;
        let threshold_x = 0.01 * clip.size_x();
        let threshold_y = 0.01 * clip.size_y();
        if bounds.xmin < clip.xmin + threshold_x {
            bounds.xmin = clip.xmin;
        }
        if bounds.ymin < clip.ymin + threshold_y {
            bounds.ymin = clip.ymin;
        }
        if bounds.xmax > clip.xmax - threshold_x {
            bounds.xmax = clip.xmax;
        }
        if bounds.ymax > clip.ymax - threshold_y {
            bounds.ymax = clip.ymax;
        }
    }
    cumap.curr = bounds;
}
pub fn curvemap_buttons_zoom_in(cumap: &mut CurveMapping) -> bool {
    if !curvemap_can_zoom_in(cumap) {
        return false;
    }
    curvemap_zoom(cumap, 0.7692);
    true
}
pub fn curvemap_buttons_zoom_out(cumap: &mut CurveMapping) -> bool {
    if !curvemap_can_zoom_out(cumap) {
        return false;
    }
    curvemap_zoom(cumap, 1.3);
    true
}
pub fn curvemap_reset_view(cumap: &mut CurveMapping) {
    cumap.curr = cumap.clipr;
}

/// Clipping popup fields: checkbox + min/max with cross limits.
#[derive(Clone, Debug, PartialEq)]
pub struct ClippingField {
    pub label: String,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: i32,
    pub precision: i32,
}
pub fn curvemap_clipping_fields(cumap: &CurveMapping) -> (bool, Vec<ClippingField>) {
    let field = |label: &str, value: f32, min: f32, max: f32| ClippingField {
        label: label.into(),
        value,
        min,
        max,
        step: 10,
        precision: 2,
    };
    (
        cumap.flag & CUMA_DO_CLIP != 0,
        vec![
            field("Min X:", cumap.clipr.xmin, -100.0, cumap.clipr.xmax),
            field("Min Y:", cumap.clipr.ymin, -100.0, cumap.clipr.ymax),
            field("Max X:", cumap.clipr.xmax, cumap.clipr.xmin, 100.0),
            field("Max Y:", cumap.clipr.ymax, cumap.clipr.ymin, 100.0),
        ],
    )
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolsItem {
    pub label: String,
    pub action: String,
}

/// `curvemap_tools_func` menu (extend items hidden when wrapping or
/// when extend controls are not shown).
pub fn curvemap_tools_menu(cumap: &CurveMapping, show_extend: bool) -> Vec<ToolsItem> {
    let mut items = vec![ToolsItem {
        label: "Reset View".into(),
        action: "reset_view".into(),
    }];
    if show_extend && cumap.flag & CUMA_USE_WRAPPING == 0 {
        items.push(ToolsItem {
            label: "Extend Horizontal".into(),
            action: "extend_horizontal".into(),
        });
        items.push(ToolsItem {
            label: "Extend Extrapolated".into(),
            action: "extend_extrapolated".into(),
        });
    }
    items.push(ToolsItem {
        label: "Reset Curve".into(),
        action: "reset_curve".into(),
    });
    items
}

pub fn curvemap_apply_tools_action(
    cumap: &mut CurveMapping,
    action: &str,
    reset_mode: SlopeType,
) -> bool {
    match action {
        "reset_view" => {
            curvemap_reset_view(cumap);
            true
        }
        "extend_horizontal" => {
            cumap.flag &= !CUMA_EXTEND_EXTRAPOLATE;
            true
        }
        "extend_extrapolated" => {
            cumap.flag |= CUMA_EXTEND_EXTRAPOLATE;
            true
        }
        "reset_curve" => {
            let preset = cumap.preset;
            for cm in cumap.cm.iter_mut() {
                *cm = preset_curve(preset, reset_mode, cumap.clipr);
            }
            true
        }
        _ => false,
    }
}

/// Preset point sets within the clip rect (BKE_curvemap_reset stand-in).
pub fn preset_curve(preset: CurvePreset, slope: SlopeType, clip: RectF) -> CurveMap {
    let (x0, x1, y0, y1) = (clip.xmin, clip.xmax, clip.ymin, clip.ymax);
    let mid_x = (x0 + x1) / 2.0;
    let pts: Vec<(f32, f32)> = match preset {
        CurvePreset::Line => vec![(x0, y0), (x1, y1)],
        CurvePreset::Max => vec![(x0, y1), (x1, y1)],
        CurvePreset::Smooth => vec![(x0, y0), (mid_x, (y0 + y1) / 2.0), (x1, y1)],
        CurvePreset::Round => vec![
            (x0, y0),
            (x0 + 0.25 * (x1 - x0), y0 + 0.75 * (y1 - y0)),
            (x1, y1),
        ],
        CurvePreset::Root => vec![
            (x0, y0),
            (x0 + 0.1 * (x1 - x0), y0 + 0.5 * (y1 - y0)),
            (x1, y1),
        ],
        CurvePreset::Sharp => vec![
            (x0, y0),
            (x0 + 0.75 * (x1 - x0), y0 + 0.25 * (y1 - y0)),
            (x1, y1),
        ],
    };
    let mut points: Vec<CurveMapPoint> = pts
        .into_iter()
        .map(|(x, y)| CurveMapPoint {
            x,
            y,
            handle: HandleType::Auto,
            selected: false,
        })
        .collect();
    if slope == SlopeType::Negative {
        for p in points.iter_mut() {
            p.y = y0 + y1 - p.y;
        }
        points.reverse();
        for p in points.iter_mut() {
            p.x = x0 + x1 - p.x;
        }
        points.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));
    }
    CurveMap { points, active: 0 }
}

/// Preset buttons row: (icon, tip, preset).
pub fn preset_buttons() -> Vec<(&'static str, &'static str, CurvePreset)> {
    vec![
        ("SMOOTHCURVE", "Smooth preset", CurvePreset::Smooth),
        ("SPHERECURVE", "Round preset", CurvePreset::Round),
        ("ROOTCURVE", "Root preset", CurvePreset::Root),
        ("SHARPCURVE", "Sharp preset", CurvePreset::Sharp),
        ("LINCURVE", "Linear preset", CurvePreset::Line),
        ("NOCURVE", "Constant preset", CurvePreset::Max),
    ]
}

/// Applying a preset clears extrapolation and resets all curves.
pub fn apply_preset(cumap: &mut CurveMapping, preset: CurvePreset, neg_slope: bool) {
    cumap.flag &= !CUMA_EXTEND_EXTRAPOLATE;
    cumap.preset = preset;
    let slope = if neg_slope {
        SlopeType::Negative
    } else {
        SlopeType::Positive
    };
    for cm in cumap.cm.iter_mut() {
        *cm = preset_curve(preset, slope, cumap.clipr);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveMappingLabels {
    None,
    Xyz,
    Crgb,
    Hsv,
}
pub fn curvemap_curves_num(labels: CurveMappingLabels) -> usize {
    match labels {
        CurveMappingLabels::None => 1,
        CurveMappingLabels::Xyz | CurveMappingLabels::Crgb | CurveMappingLabels::Hsv => 4,
    }
}

/// Channel selector buttons: (curve index, tip). CRGB includes the
/// combined curve (index 3) unless tone is filmlike.
pub fn channel_buttons(
    labels: CurveMappingLabels,
    tone: Tone,
) -> Vec<(usize, &'static str)> {
    match labels {
        CurveMappingLabels::None => vec![],
        CurveMappingLabels::Xyz => vec![(0, "X"), (1, "Y"), (2, "Z")],
        CurveMappingLabels::Crgb => {
            let mut v = Vec::new();
            if tone != Tone::Filmlike {
                v.push((3, "Combined channels"));
            }
            v.extend([(0, "Red channel"), (1, "Green channel"), (2, "Blue channel")]);
            v
        }
        CurveMappingLabels::Hsv => vec![
            (0, "Hue level"),
            (1, "Saturation level"),
            (2, "Value level"),
        ],
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurveLayout {
    pub curves_num: usize,
    pub channels: Vec<(usize, &'static str)>,
    pub show_tone: bool,
    pub show_zoom: bool,
    pub clip_icon: &'static str,
    pub show_levels: bool,
    pub show_presets: bool,
    pub handle_buttons: Vec<(&'static str, bool)>, // (tip, active)
    pub delete_enabled: bool,
    pub active_point: Option<(f32, f32)>,
}

/// `curvemap_buttons_layout` decisions.
#[allow(clippy::too_many_arguments)]
pub fn curvemap_buttons_layout(
    cumap: &CurveMapping,
    labels: CurveMappingLabels,
    levels: bool,
    brush: bool,
    tone: bool,
    presets: bool,
) -> CurveLayout {
    let active_cm = cumap.cm.get(cumap.cur);
    let active_point = active_cm.and_then(|cm| cm.points.get(cm.active));
    let handle = active_point.map(|p| p.handle);
    CurveLayout {
        curves_num: curvemap_curves_num(labels),
        channels: channel_buttons(labels, cumap.tone),
        show_tone: tone,
        show_zoom: cumap.flag & CUMA_USE_WRAPPING == 0,
        clip_icon: if cumap.flag & CUMA_DO_CLIP != 0 {
            "CLIPUV_HLT"
        } else {
            "CLIPUV_DEHLT"
        },
        show_levels: levels && !brush,
        show_presets: presets,
        handle_buttons: vec![
            ("Auto handle", handle == Some(HandleType::Auto)),
            ("Vector handle", handle == Some(HandleType::Vector)),
            ("Auto clamped", handle == Some(HandleType::AutoClamped)),
        ],
        delete_enabled: active_cm.map(|cm| cm.selected_count() > 0).unwrap_or(false),
        active_point: active_point.map(|p| (p.x, p.y)),
    }
}

/// Set handle type on selected points (or active point).
pub fn set_handle_type(cm: &mut CurveMap, handle: HandleType) -> usize {
    let mut changed = 0;
    let any_selected = cm.selected_count() > 0;
    for (i, p) in cm.points.iter_mut().enumerate() {
        if p.selected || (!any_selected && i == cm.active) {
            p.handle = handle;
            changed += 1;
        }
    }
    changed
}

/// Levels reset button: black/white levels back to 0/1, preset line.
pub fn reset_levels(cumap: &mut CurveMapping) {
    cumap.black_level = [0.0; 3];
    cumap.white_level = [1.0; 3];
    cumap.preset = CurvePreset::Line;
    for cm in cumap.cm.iter_mut() {
        *cm = preset_curve(CurvePreset::Line, SlopeType::Positive, cumap.clipr);
    }
}

/// `template_curve_mapping` / preview gating.
pub fn template_curve_mapping(prop_is_pointer: bool, is_curve_mapping: bool) -> bool {
    prop_is_pointer && is_curve_mapping
}
pub fn template_curve_mapping_preview(
    prop_is_pointer: bool,
    is_curve_mapping: bool,
    labels: CurveMappingLabels,
) -> Option<CurveMappingLabels> {
    if prop_is_pointer && is_curve_mapping {
        Some(labels)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_in_out_and_clip_snap() {
        let mut cumap = CurveMapping::default();
        assert!(!curvemap_can_zoom_out(&cumap)); // curr == clip
        assert!(curvemap_buttons_zoom_in(&mut cumap));
        assert!(cumap.curr.size_x() < 1.0);
        assert!(curvemap_can_zoom_out(&cumap));
        assert!(curvemap_buttons_zoom_out(&mut cumap));
        // Snapped back to clip bounds.
        assert_eq!(cumap.curr, cumap.clipr);
    }
    #[test]
    fn zoom_limits_without_clip() {
        let mut cumap = CurveMapping::default();
        cumap.flag = 0;
        assert!(curvemap_can_zoom_in(&cumap) && curvemap_can_zoom_out(&cumap));
    }
    #[test]
    fn preset_apply_clears_extrapolate() {
        let mut cumap = CurveMapping::default();
        cumap.flag |= CUMA_EXTEND_EXTRAPOLATE;
        apply_preset(&mut cumap, CurvePreset::Max, false);
        assert_eq!(cumap.flag & CUMA_EXTEND_EXTRAPOLATE, 0);
        assert_eq!(cumap.cm[0].evaluate(0.5), 1.0);
        apply_preset(&mut cumap, CurvePreset::Line, true);
        assert_eq!(cumap.cm[0].evaluate(0.0), 1.0);
        assert_eq!(cumap.cm[0].evaluate(1.0), 0.0);
    }
    #[test]
    fn channels_by_labels_and_tone() {
        assert_eq!(channel_buttons(CurveMappingLabels::Crgb, Tone::Standard).len(), 4);
        assert_eq!(channel_buttons(CurveMappingLabels::Crgb, Tone::Filmlike).len(), 3);
        assert_eq!(curvemap_curves_num(CurveMappingLabels::None), 1);
        assert_eq!(curvemap_curves_num(CurveMappingLabels::Hsv), 4);
    }
    #[test]
    fn tools_menu_extend_visibility() {
        let mut cumap = CurveMapping::default();
        assert_eq!(curvemap_tools_menu(&cumap, true).len(), 4);
        cumap.flag |= CUMA_USE_WRAPPING;
        assert_eq!(curvemap_tools_menu(&cumap, true).len(), 2);
        assert!(curvemap_apply_tools_action(&mut cumap, "extend_extrapolated", SlopeType::Positive));
        assert!(cumap.flag & CUMA_EXTEND_EXTRAPOLATE != 0);
    }
    #[test]
    fn handle_type_selected_only() {
        let mut cm = CurveMap::default();
        cm.points[1].selected = true;
        assert_eq!(set_handle_type(&mut cm, HandleType::Vector), 1);
        assert_eq!(cm.points[0].handle, HandleType::Auto);
        assert_eq!(cm.delete_selected(), 1);
    }
}
