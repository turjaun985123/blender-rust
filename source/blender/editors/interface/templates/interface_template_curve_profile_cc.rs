//! Curve-profile template: presets, zoom/clip, reverse path,
//! point selection/edit decisions over a stand-in CurveProfile.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_curve_profile.cc";
pub const ORIGINAL_LINES: u32 = 543;
pub const STATUS: &str =
    "written-partial: profile widget drawing, RNA binding, BKE profile sampling";

pub const PROF_USE_CLIP: i32 = 1 << 0;
pub const PROF_DIRTY_PRESET: i32 = 1 << 1;
pub const PROF_SELECT: i32 = 1 << 0;
pub const PROF_H1_SELECT: i32 = 1 << 1;
pub const PROF_H2_SELECT: i32 = 1 << 2;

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
pub enum CurveProfilePreset {
    Line,
    Supports,
    Cornice,
    Crown,
    Steps,
}
impl CurveProfilePreset {
    /// Dynamic presets can be re-applied after edits.
    pub fn is_dynamic(&self) -> bool {
        matches!(self, CurveProfilePreset::Steps | CurveProfilePreset::Supports)
    }
}

/// Preset menu entries: (label, preset).
pub fn curve_profile_presets() -> Vec<(&'static str, CurveProfilePreset)> {
    vec![
        ("Default", CurveProfilePreset::Line),
        ("Support Loops", CurveProfilePreset::Supports),
        ("Cornice Molding", CurveProfilePreset::Cornice),
        ("Crown Molding", CurveProfilePreset::Crown),
        ("Steps", CurveProfilePreset::Steps),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProfilePoint {
    pub x: f32,
    pub y: f32,
    pub flag: i32,
}
impl ProfilePoint {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y, flag: 0 }
    }
    pub fn is_selected(&self) -> bool {
        self.flag & (PROF_SELECT | PROF_H1_SELECT | PROF_H2_SELECT) != 0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CurveProfile {
    pub flag: i32,
    pub preset: CurveProfilePreset,
    pub path: Vec<ProfilePoint>,
    pub view: RectF,
    pub clip: RectF,
    pub use_sample_straight_edges: bool,
    pub use_sample_even_lengths: bool,
}
impl Default for CurveProfile {
    fn default() -> Self {
        Self {
            flag: PROF_USE_CLIP,
            preset: CurveProfilePreset::Line,
            path: vec![ProfilePoint::new(0.0, 0.0), ProfilePoint::new(1.0, 1.0)],
            view: RectF {
                xmin: 0.0,
                xmax: 1.0,
                ymin: 0.0,
                ymax: 1.0,
            },
            clip: RectF {
                xmin: 0.0,
                xmax: 1.0,
                ymin: 0.0,
                ymax: 1.0,
            },
            use_sample_straight_edges: false,
            use_sample_even_lengths: false,
        }
    }
}
impl CurveProfile {
    /// Piecewise-linear profile height at x.
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.path.is_empty() {
            return 0.0;
        }
        if x <= self.path[0].x {
            return self.path[0].y;
        }
        let last = self.path[self.path.len() - 1];
        if x >= last.x {
            return last.y;
        }
        for pair in self.path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if x >= a.x && x <= b.x {
                let span = b.x - a.x;
                let t = if span > 0.0 { (x - a.x) / span } else { 0.0 };
                return a.y + (b.y - a.y) * t;
            }
        }
        last.y
    }
    pub fn selected_indices(&self) -> Vec<usize> {
        self.path
            .iter()
            .enumerate()
            .filter(|(_, p)| p.is_selected())
            .map(|(i, _)| i)
            .collect()
    }
    /// Endpoints selected as whole points cannot be deleted freely;
    /// delete is enabled when a non-endpoint (or handle) is selected.
    pub fn can_delete_selected(&self) -> bool {
        let len = self.path.len();
        self.path.iter().enumerate().any(|(i, p)| {
            p.is_selected() && !((i == 0 || i + 1 == len) && p.flag & PROF_SELECT != 0 && len <= 2)
        }) && len > 2
    }
    pub fn remove_selected(&mut self) -> usize {
        let before = self.path.len();
        // Keep at least the two endpoints.
        let mut kept: Vec<ProfilePoint> = Vec::new();
        for (i, p) in self.path.iter().enumerate() {
            let endpoint = i == 0 || i + 1 == before;
            if p.is_selected() && !endpoint {
                continue;
            }
            let mut p = *p;
            p.flag &= !(PROF_SELECT | PROF_H1_SELECT | PROF_H2_SELECT);
            kept.push(p);
        }
        self.path = kept;
        before - self.path.len()
    }
    /// Remove consecutive duplicate points (PROF_UPDATE_REMOVE_DOUBLES).
    pub fn remove_doubles(&mut self, epsilon: f32) -> usize {
        let before = self.path.len();
        self.path.dedup_by(|a, b| (a.x - b.x).abs() < epsilon && (a.y - b.y).abs() < epsilon);
        before - self.path.len()
    }
    pub fn clip_points(&mut self) {
        if self.flag & PROF_USE_CLIP != 0 {
            for p in self.path.iter_mut() {
                p.x = p.x.clamp(self.clip.xmin, self.clip.xmax);
                p.y = p.y.clamp(self.clip.ymin, self.clip.ymax);
            }
        }
    }
}

/// Preset point sets (BKE_curveprofile_reset stand-in).
pub fn preset_path(preset: CurveProfilePreset) -> Vec<ProfilePoint> {
    let pts: &[(f32, f32)] = match preset {
        CurveProfilePreset::Line => &[(0.0, 0.0), (1.0, 1.0)],
        CurveProfilePreset::Supports => &[
            (0.0, 0.0),
            (0.25, 0.0),
            (0.25, 0.25),
            (0.75, 0.75),
            (0.75, 1.0),
            (1.0, 1.0),
        ],
        CurveProfilePreset::Cornice => &[
            (0.0, 0.0),
            (0.5, 0.0),
            (0.5, 0.5),
            (1.0, 0.5),
            (1.0, 1.0),
        ],
        CurveProfilePreset::Crown => &[
            (0.0, 0.0),
            (0.2, 0.6),
            (0.5, 0.8),
            (0.8, 0.9),
            (1.0, 1.0),
        ],
        CurveProfilePreset::Steps => &[
            (0.0, 0.0),
            (0.33, 0.0),
            (0.33, 0.33),
            (0.66, 0.33),
            (0.66, 0.66),
            (1.0, 0.66),
            (1.0, 1.0),
        ],
    };
    pts.iter().map(|(x, y)| ProfilePoint::new(*x, *y)).collect()
}

pub fn apply_preset(profile: &mut CurveProfile, preset: CurveProfilePreset) -> &'static str {
    profile.preset = preset;
    profile.path = preset_path(preset);
    profile.flag &= !PROF_DIRTY_PRESET;
    profile.view = profile.clip;
    "Reset Curve Profile"
}

/// Mark edited: dynamic presets become dirty (re-apply offered).
pub fn mark_edited(profile: &mut CurveProfile) {
    if profile.preset.is_dynamic() {
        profile.flag |= PROF_DIRTY_PRESET;
    }
}
pub fn show_apply_preset(profile: &CurveProfile) -> bool {
    profile.flag & PROF_DIRTY_PRESET != 0 && profile.preset.is_dynamic()
}

/// Tools menu: reset view / reset curve.
pub fn curve_profile_tools_menu() -> Vec<(&'static str, &'static str)> {
    vec![
        ("Reset View", "reset_view"),
        ("Reset Curve", "reset_curve"),
    ]
}
pub fn apply_tools_action(profile: &mut CurveProfile, action: &str) -> bool {
    match action {
        "reset_view" => {
            profile.view = profile.clip;
            true
        }
        "reset_curve" => {
            let preset = profile.preset;
            apply_preset(profile, preset);
            true
        }
        _ => false,
    }
}

pub fn curve_profile_can_zoom_in(profile: &CurveProfile) -> bool {
    profile.flag & PROF_USE_CLIP == 0 || profile.view.size_x() > 0.05 * profile.clip.size_x()
}
pub fn curve_profile_can_zoom_out(profile: &CurveProfile) -> bool {
    profile.flag & PROF_USE_CLIP == 0 || profile.view.size_x() < profile.clip.size_x()
}

fn zoom(profile: &mut CurveProfile, scale: f32) {
    let offset_x = profile.view.size_x() * 0.5 * (scale - 1.0);
    let offset_y = profile.view.size_y() * 0.5 * (scale - 1.0);
    let mut view = RectF {
        xmin: profile.view.xmin - offset_x,
        xmax: profile.view.xmax + offset_x,
        ymin: profile.view.ymin - offset_y,
        ymax: profile.view.ymax + offset_y,
    };
    if profile.flag & PROF_USE_CLIP != 0 {
        let clip = profile.clip;
        let tx = 0.01 * clip.size_x();
        let ty = 0.01 * clip.size_y();
        if view.xmin < clip.xmin + tx {
            view.xmin = clip.xmin;
        }
        if view.ymin < clip.ymin + ty {
            view.ymin = clip.ymin;
        }
        if view.xmax > clip.xmax - tx {
            view.xmax = clip.xmax;
        }
        if view.ymax > clip.ymax - ty {
            view.ymax = clip.ymax;
        }
    }
    profile.view = view;
}
pub fn curve_profile_zoom_in(profile: &mut CurveProfile) -> bool {
    if !curve_profile_can_zoom_in(profile) {
        return false;
    }
    zoom(profile, 0.7692);
    true
}
pub fn curve_profile_zoom_out(profile: &mut CurveProfile) -> bool {
    if !curve_profile_can_zoom_out(profile) {
        return false;
    }
    zoom(profile, 1.3);
    true
}

/// Reverse Path: mirror points so the profile runs the other way.
pub fn reverse_path(profile: &mut CurveProfile) {
    let (x0, x1, y0, y1) = (
        profile.clip.xmin,
        profile.clip.xmax,
        profile.clip.ymin,
        profile.clip.ymax,
    );
    for p in profile.path.iter_mut() {
        p.x = x0 + x1 - p.x;
        p.y = y0 + y1 - p.y;
        p.flag = 0;
    }
    profile.path.reverse();
    mark_edited(profile);
}

pub fn toggle_clipping(profile: &mut CurveProfile) -> &'static str {
    profile.flag ^= PROF_USE_CLIP;
    if profile.flag & PROF_USE_CLIP != 0 {
        "CLIPUV_HLT"
    } else {
        "CLIPUV_DEHLT"
    }
}
pub fn clip_icon(profile: &CurveProfile) -> &'static str {
    if profile.flag & PROF_USE_CLIP != 0 {
        "CLIPUV_HLT"
    } else {
        "CLIPUV_DEHLT"
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProfileLayout {
    pub show_apply_preset: bool,
    pub clip_icon: &'static str,
    pub selected: Vec<usize>,
    pub delete_enabled: bool,
    pub sample_props: Vec<&'static str>,
}

/// `CurveProfile_buttons_layout` decisions.
pub fn curve_profile_buttons_layout(profile: &CurveProfile) -> ProfileLayout {
    ProfileLayout {
        show_apply_preset: show_apply_preset(profile),
        clip_icon: clip_icon(profile),
        selected: profile.selected_indices(),
        delete_enabled: profile.can_delete_selected(),
        sample_props: vec!["use_sample_straight_edges", "use_sample_even_lengths"],
    }
}

/// `template_curve_profile` gating.
pub fn template_curve_profile(prop_is_pointer: bool, is_curve_profile: bool) -> bool {
    prop_is_pointer && is_curve_profile
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_and_dirty_reapply() {
        let mut profile = CurveProfile::default();
        apply_preset(&mut profile, CurveProfilePreset::Steps);
        assert_eq!(profile.path.len(), 7);
        assert!(!show_apply_preset(&profile));
        mark_edited(&mut profile);
        assert!(show_apply_preset(&profile));
        apply_preset(&mut profile, CurveProfilePreset::Line);
        mark_edited(&mut profile);
        assert!(!show_apply_preset(&profile)); // not dynamic
    }
    #[test]
    fn zoom_and_clip_toggle() {
        let mut profile = CurveProfile::default();
        assert!(!curve_profile_can_zoom_out(&profile));
        assert!(curve_profile_zoom_in(&mut profile));
        assert!(profile.view.size_x() < 1.0);
        assert!(curve_profile_zoom_out(&mut profile));
        assert_eq!(profile.view, profile.clip);
        assert_eq!(toggle_clipping(&mut profile), "CLIPUV_DEHLT");
        assert!(curve_profile_can_zoom_out(&profile));
    }
    #[test]
    fn reverse_path_mirrors() {
        let mut profile = CurveProfile::default();
        apply_preset(&mut profile, CurveProfilePreset::Cornice);
        let before = profile.evaluate(0.25);
        reverse_path(&mut profile);
        assert!((profile.evaluate(0.75) - (1.0 - before)).abs() < 1e-6);
        assert!(profile.path[0].x <= profile.path[profile.path.len() - 1].x);
    }
    #[test]
    fn delete_selected_keeps_endpoints() {
        let mut profile = CurveProfile::default();
        apply_preset(&mut profile, CurveProfilePreset::Steps);
        profile.path[2].flag = PROF_SELECT;
        profile.path[0].flag = PROF_SELECT;
        assert!(profile.can_delete_selected());
        assert_eq!(profile.remove_selected(), 1);
        assert_eq!(profile.path.len(), 6);
        assert_eq!(profile.path[0].x, 0.0);
    }
    #[test]
    fn remove_doubles_and_clip() {
        let mut profile = CurveProfile::default();
        profile.path = vec![
            ProfilePoint::new(0.0, 0.0),
            ProfilePoint::new(0.0, 0.0),
            ProfilePoint::new(2.0, 2.0),
        ];
        assert_eq!(profile.remove_doubles(1e-6), 1);
        profile.clip_points();
        assert_eq!(profile.path[1].x, 1.0);
    }
}
