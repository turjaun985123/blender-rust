//! Animation editor drawing helpers: current-frame line, frame-range
//! overlays, NLA time mapping, F-curve normalization and unit mapping.
//!
//! Original: `source/blender/editors/animation/anim_draw.cc`.
//! GPU immediate-mode drawing is recorded as [`DrawPrim`]s; all range,
//! mapping and scaling decisions are computed here.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/anim_draw.cc";
pub const ORIGINAL_LINES: u32 = 890;
pub const STATUS: &str = "written-partial: GPU drawing recorded as primitives; RNA property resolution for unit mapping replaced by explicit property subtype input";

pub mod unitconv {
    pub const NORMALIZE: i16 = 1 << 0;
    pub const NORMALIZE_FREEZE: i16 = 1 << 1;
    pub const RESTORE: i16 = 1 << 2;
}
pub mod drawcfra {
    pub const WIDE: i16 = 1 << 0;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub xmin: f32, pub ymin: f32, pub xmax: f32, pub ymax: f32 }
impl Rect {
    pub fn width(&self) -> f32 { self.xmax - self.xmin }
    pub fn height(&self) -> f32 { self.ymax - self.ymin }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawPrim {
    Line { x: f32, ymin: f32, ymax: f32, width: f32, color: [f32; 4] },
    Rect { rect: Rect, color: [f32; 4] },
    StripedRect { rect: Rect, color: [f32; 4] },
}

#[derive(Clone, Copy, Debug)]
pub struct SceneRange {
    pub start: i32, pub end: i32,
    pub preview_start: i32, pub preview_end: i32,
    pub use_preview: bool,
    pub current_frame: i32, pub subframe: f32,
}
impl SceneRange {
    pub fn playback_range(&self) -> (i32, i32) {
        if self.use_preview { (self.preview_start, self.preview_end) }
        else { (self.start, self.end) }
    }
}

/// `ANIM_draw_cfra`.
pub fn draw_cfra(scene: &SceneRange, view: Rect, flag: i16,
                 color: [f32; 4]) -> Vec<DrawPrim> {
    let time = scene.current_frame as f32 + scene.subframe;
    vec![DrawPrim::Line {
        x: time, ymin: view.ymin, ymax: view.ymax,
        width: if flag & drawcfra::WIDE != 0 { 3.0 } else { 2.0 },
        color,
    }]
}

/// `ANIM_draw_previewrange`: darkened area outside the preview range,
/// only when preview range is on and non-degenerate.
pub fn draw_previewrange(scene: &SceneRange, view: Rect,
                         end_frame_width: i32, color: [f32; 4]) -> Vec<DrawPrim> {
    if !scene.use_preview { return Vec::new(); }
    if scene.preview_start >= scene.preview_end + end_frame_width {
        return Vec::new();
    }
    let mut out = Vec::new();
    if view.xmin < scene.preview_start as f32 {
        out.push(DrawPrim::Rect { color, rect: Rect {
            xmin: view.xmin, xmax: scene.preview_start as f32,
            ymin: view.ymin, ymax: view.ymax } });
    }
    let end = (scene.preview_end + end_frame_width) as f32;
    if end < view.xmax {
        out.push(DrawPrim::Rect { color, rect: Rect {
            xmin: end, xmax: view.xmax, ymin: view.ymin, ymax: view.ymax } });
    }
    out
}

/// `ANIM_draw_scene_strip_range`: gated by overlay + workspace flags.
pub fn draw_scene_strip_range(show_overlays: bool, show_strip_range: bool,
                              workspace_uses_strip_range: bool,
                              range: Option<(f32, f32)>, view: Rect,
                              color: [f32; 4]) -> Vec<DrawPrim> {
    if !show_overlays || !show_strip_range || !workspace_uses_strip_range {
        return Vec::new();
    }
    let Some((start, end)) = range else { return Vec::new() };
    vec![
        DrawPrim::Rect { color, rect: Rect { xmin: view.xmin, xmax: start,
                                             ymin: view.ymin, ymax: view.ymax } },
        DrawPrim::Rect { color, rect: Rect { xmin: end, xmax: view.xmax,
                                             ymin: view.ymin, ymax: view.ymax } },
    ]
}

/// `ANIM_draw_framerange`: darken outside the scene frame range.
pub fn draw_framerange(scene: &SceneRange, view: Rect,
                       color: [f32; 4]) -> Vec<DrawPrim> {
    if scene.start >= scene.end { return Vec::new(); }
    let mut out = Vec::new();
    if view.xmin < scene.start as f32 {
        out.push(DrawPrim::Rect { color, rect: Rect {
            xmin: view.xmin, xmax: scene.start as f32,
            ymin: view.ymin, ymax: view.ymax } });
    }
    if (scene.end as f32) < view.xmax {
        out.push(DrawPrim::Rect { color, rect: Rect {
            xmin: scene.end as f32, xmax: view.xmax,
            ymin: view.ymin, ymax: view.ymax } });
    }
    out
}

/// `ANIM_draw_action_framerange`: diagonal-striped area outside an
/// action's manual frame range.
pub fn draw_action_framerange(has_frame_range: bool, range: (f32, f32),
                              ymin: f32, ymax: f32, view: Rect,
                              color: [f32; 4]) -> Vec<DrawPrim> {
    if !has_frame_range || ymin > ymax || range.0 >= range.1 {
        return Vec::new();
    }
    let mut out = Vec::new();
    if view.xmin < range.0 {
        out.push(DrawPrim::StripedRect { color, rect: Rect {
            xmin: view.xmin, xmax: range.0, ymin, ymax } });
    }
    if range.1 < view.xmax {
        out.push(DrawPrim::StripedRect { color, rect: Rect {
            xmin: range.1, xmax: view.xmax, ymin, ymax } });
    }
    out
}

// ---------------------------------------------------------------- NLA ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelKind {
    Summary, Fcurve, NlaCurve, GpDatablock, GpLayer, GreasePencilDatablock,
    GreasePencilLayerGroup, GreasePencilLayer, MaskDatablock, MaskLayer,
    Other,
}

/// `ANIM_nla_mapping_allowed`.
pub fn nla_mapping_allowed(kind: ChannelKind, fcurve_is_driver: bool) -> bool {
    use ChannelKind::*;
    match kind {
        NlaCurve | GpDatablock | GpLayer | GreasePencilDatablock
        | GreasePencilLayerGroup | GreasePencilLayer | MaskDatablock
        | MaskLayer | Summary => false,
        Fcurve => !fcurve_is_driver,
        Other => true,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeMapping {
    pub scale: f32,
    pub offset: f32,
    pub scale_offset: f32,
}
impl Default for TimeMapping {
    fn default() -> Self { Self { scale: 1.0, offset: 0.0, scale_offset: 0.0 } }
}
impl TimeMapping {
    pub fn is_identity(&self) -> bool {
        self.scale == 1.0 && self.offset == 0.0 && self.scale_offset == 0.0
    }
    /// Action time -> scene time.
    pub fn apply(&self, frame: f32) -> f32 {
        self.offset + (frame - self.scale_offset) * self.scale
    }
    /// Scene time -> action time.
    pub fn restore(&self, frame: f32) -> f32 {
        if self.scale == 0.0 { return frame; }
        self.scale_offset + (frame - self.offset) / self.scale
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NlaStrip {
    pub start: f32, pub end: f32,
    pub act_start: f32, pub act_end: f32,
    pub scale: f32,
    pub reverse: bool,
    pub user_time_curve: bool,
}

/// `ANIM_nla_time_mapping_get`.
pub fn nla_time_mapping_get(kind: ChannelKind, fcurve_is_driver: bool,
                            has_adt: bool, edit_on: bool, edit_nomap: bool,
                            strip: Option<&NlaStrip>) -> TimeMapping {
    if !nla_mapping_allowed(kind, fcurve_is_driver) {
        return TimeMapping::default();
    }
    if !has_adt || !edit_on || edit_nomap {
        return TimeMapping::default();
    }
    let Some(strip) = strip else { return TimeMapping::default() };
    if strip.user_time_curve {
        return TimeMapping::default(); // non-linear, no linear mapping
    }
    if strip.reverse {
        TimeMapping { scale: -strip.scale, offset: strip.end,
                      scale_offset: strip.act_start }
    } else {
        TimeMapping { scale: strip.scale, offset: strip.start,
                      scale_offset: strip.act_start }
    }
}

/// `ANIM_nla_tweakedit_remap` (mode: apply vs restore).
pub fn nla_tweakedit_remap(mapping: &TimeMapping, allowed: bool,
                           frame: f32, restore: bool) -> f32 {
    if !allowed { return frame; }
    if restore { mapping.restore(frame) } else { mapping.apply(frame) }
}

#[derive(Clone, Copy, Debug)]
pub struct BezKey {
    pub frame: f32, pub value: f32,
    pub handle_left: (f32, f32), pub handle_right: (f32, f32),
}

/// `ANIM_nla_mapping_apply_fcurve`: remap key (and optionally handle)
/// x-coordinates; no-op without NLA tracks.
pub fn nla_mapping_apply_fcurve(keys: &mut [BezKey], mapping: &TimeMapping,
                                has_nla_tracks: bool, restore: bool,
                                only_keys: bool) {
    if !has_nla_tracks || mapping.is_identity() { return; }
    let map = |x: f32| if restore { mapping.restore(x) } else { mapping.apply(x) };
    for key in keys.iter_mut() {
        key.frame = map(key.frame);
        if !only_keys {
            key.handle_left.0 = map(key.handle_left.0);
            key.handle_right.0 = map(key.handle_right.0);
        }
    }
}

// ------------------------------------------------------- normalization ---

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitMapping { pub scale: f32, pub offset: f32 }
impl Default for UnitMapping {
    fn default() -> Self { Self { scale: 1.0, offset: 0.0 } }
}
impl UnitMapping {
    pub fn apply(&self, value: f32) -> f32 { (value + self.offset) * self.scale }
}

/// `ANIM_get_normalization_flags` for the Graph editor.
pub fn normalization_flags(is_graph: bool, normalize: bool, freeze: bool) -> i16 {
    if !is_graph || !normalize { return 0; }
    unitconv::NORMALIZE | if freeze { unitconv::NORMALIZE_FREEZE } else { 0 }
}

/// Value range of keys inside the (preview) frame range
/// (`fcurve_scene_coord_range_get`, keyframe-point approximation).
pub fn fcurve_coord_range(keys: &[BezKey], frame_range: Option<(f32, f32)>)
    -> Option<(f32, f32)> {
    let mut range: Option<(f32, f32)> = None;
    for key in keys {
        if let Some((lo, hi)) = frame_range {
            if key.frame < lo || key.frame > hi { continue; }
        }
        range = Some(match range {
            None => (key.value, key.value),
            Some((mn, mx)) => (mn.min(key.value), mx.max(key.value)),
        });
    }
    range
}

/// `normalization_factor_get`: map the value range onto [-1, 1];
/// flat curves are brought to the zero line. `prev` carries the frozen
/// factor/offset stored on the F-curve.
pub fn normalization_factor(keys: &[BezKey], frame_range: Option<(f32, f32)>,
                            flag: i16, prev: &mut UnitMapping,
                            transform_in_progress: bool) -> UnitMapping {
    if flag & unitconv::RESTORE != 0 {
        return UnitMapping { scale: 1.0 / prev.scale.max(f32::EPSILON),
                             offset: prev.offset };
    }
    if flag & unitconv::NORMALIZE_FREEZE != 0 || transform_in_progress {
        if prev.scale == 0.0 { return UnitMapping::default(); }
        return *prev;
    }
    let mapping = match fcurve_coord_range(keys, frame_range) {
        Some((mn, mx)) if mx > mn && (mx - mn) > 1e-6 => {
            let range = mx - mn;
            UnitMapping { scale: 2.0 / range, offset: -mn - range / 2.0 }
        }
        Some((mn, _)) => UnitMapping { scale: 1.0, offset: -mn },
        None => UnitMapping::default(),
    };
    *prev = mapping;
    mapping
}

// ------------------------------------------------------------ units ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitSystem { None, Metric, Imperial }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyUnit { None, Rotation, Length, Mass, Time, Other }

#[derive(Clone, Copy, Debug)]
pub struct UnitSettings {
    pub system: UnitSystem,
    pub length_unit: i32, // index into the system table, -1 = adaptive
    pub mass_unit: i32,
    pub time_unit: i32,
    pub rotation_degrees: bool,
    pub scale_length: f32,
}
impl Default for UnitSettings {
    fn default() -> Self {
        Self { system: UnitSystem::Metric, length_unit: -1, mass_unit: -1,
               time_unit: -1, rotation_degrees: true, scale_length: 1.0 }
    }
}
pub const UNIT_ADAPTIVE: i32 = -1;

// Unit sizes in base units (metre / kilogram / second), table order as
// upstream `BKE_unit` definitions.
const METRIC_LENGTH: &[f64] = &[1000.0, 1.0, 0.01, 0.001, 0.000001];
const METRIC_LENGTH_IDX: &[i32] = &[0, 3, 5, 6, 7]; // km, m, cm, mm, um slots
const IMPERIAL_LENGTH: &[f64] = &[1609.344, 0.9144, 0.3048, 0.0254, 0.0000254];
const IMPERIAL_LENGTH_IDX: &[i32] = &[0, 3, 4, 5, 6]; // mi, yd, ft, in, thou
const METRIC_MASS: &[f64] = &[1000.0, 1.0, 0.001, 0.000001];
const METRIC_MASS_IDX: &[i32] = &[0, 2, 5, 6]; // t, kg, g, mg
const IMPERIAL_MASS: &[f64] = &[907.18474, 45.359237, 6.35029318, 0.45359237, 0.028349523125];
const IMPERIAL_MASS_IDX: &[i32] = &[0, 1, 2, 3, 4]; // tn, cwt, st, lb, oz
const TIME_UNITS: &[f64] = &[86400.0, 3600.0, 60.0, 1.0, 0.001, 0.000001];

fn lookup(table: &[f64], indices: &[i32], unit: i32, adaptive: f64) -> f64 {
    if unit == UNIT_ADAPTIVE { return adaptive; }
    indices.iter().position(|&i| i == unit)
        .map(|p| table[p]).unwrap_or(adaptive)
}

/// `ANIM_unit_mapping_get` (non-normalizing path). Forward mapping
/// converts stored values to display units; `RESTORE` inverts it.
pub fn unit_mapping_get(units: &UnitSettings, property: PropertyUnit,
                        flag: i16) -> UnitMapping {
    let scale_length = units.scale_length as f64;
    let forward: f64 = match property {
        PropertyUnit::None | PropertyUnit::Other => 1.0,
        PropertyUnit::Rotation => {
            if units.rotation_degrees { 180.0 / std::f64::consts::PI } else { 1.0 }
        }
        PropertyUnit::Time => {
            let size = if units.time_unit == UNIT_ADAPTIVE { 1.0 }
                else { TIME_UNITS.get(units.time_unit as usize).copied().unwrap_or(1.0) };
            1.0 / size
        }
        PropertyUnit::Length => {
            let size = match units.system {
                UnitSystem::None => return UnitMapping::default(),
                UnitSystem::Metric =>
                    lookup(METRIC_LENGTH, METRIC_LENGTH_IDX, units.length_unit, 1.0),
                UnitSystem::Imperial =>
                    lookup(IMPERIAL_LENGTH, IMPERIAL_LENGTH_IDX, units.length_unit, 0.3048),
            };
            scale_length / size
        }
        PropertyUnit::Mass => {
            let size = match units.system {
                UnitSystem::None => return UnitMapping::default(),
                UnitSystem::Metric =>
                    lookup(METRIC_MASS, METRIC_MASS_IDX, units.mass_unit, 1.0),
                UnitSystem::Imperial =>
                    lookup(IMPERIAL_MASS, IMPERIAL_MASS_IDX, units.mass_unit, 0.45359237),
            };
            // Mass scales with the cube of the scene unit scale.
            (scale_length * scale_length * scale_length) / size
        }
    };
    let scale = if flag & unitconv::RESTORE != 0 {
        if forward == 0.0 { 1.0 } else { 1.0 / forward }
    } else { forward };
    UnitMapping { scale: scale as f32, offset: 0.0 }
}

/// Classify a property by RNA path for unit mapping (the common cases;
/// custom properties carry their subtype explicitly upstream).
pub fn property_unit_for_path(rna_path: &str) -> PropertyUnit {
    let last = rna_path.rsplit('.').next().unwrap_or("");
    match last {
        "rotation_euler" | "rotation_axis_angle" => PropertyUnit::Rotation,
        "location" | "scale" if last == "location" => PropertyUnit::Length,
        _ if last.contains("location") => PropertyUnit::Length,
        _ => PropertyUnit::None,
    }
}

// ------------------------------------------------------------- misc ---

/// Previous/next keyframe frames around `current` (`find_prev_next_keyframes`).
pub fn find_prev_next_keyframes(key_frames: &[f32], current: f32)
    -> (Option<f32>, Option<f32>) {
    let prev = key_frames.iter().copied().filter(|f| *f < current)
        .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let next = key_frames.iter().copied().filter(|f| *f > current)
        .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    (prev, next)
}

/// `ANIM_center_frame`: new view x-range centred on the current frame,
/// keeping the view width.
pub fn center_frame(view: Rect, current_frame: f32) -> Rect {
    let half = view.width() * 0.5;
    Rect { xmin: current_frame - half, xmax: current_frame + half, ..view }
}

/// `ANIM_frame_range_view2d_add_xmargin`: pad a frame range by a
/// fraction of the view width on both sides.
pub fn frame_range_add_xmargin(view: Rect, range: Rect) -> Rect {
    let margin = view.width() * 0.05;
    Rect { xmin: range.xmin - margin, xmax: range.xmax + margin, ..range }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranges_and_cfra() {
        let scene = SceneRange { start: 1, end: 250, preview_start: 10,
            preview_end: 100, use_preview: true, current_frame: 24,
            subframe: 0.5 };
        let view = Rect { xmin: 0.0, ymin: -1.0, xmax: 300.0, ymax: 1.0 };
        let prims = draw_cfra(&scene, view, drawcfra::WIDE, [1.0; 4]);
        assert!(matches!(prims[0], DrawPrim::Line { x, width, .. }
            if x == 24.5 && width == 3.0));
        assert_eq!(draw_previewrange(&scene, view, 1, [0.0; 4]).len(), 2);
        assert_eq!(draw_framerange(&scene, view, [0.0; 4]).len(), 1);
        assert!(draw_action_framerange(false, (1.0, 10.0), 0.0, 1.0, view,
                                        [0.0; 4]).is_empty());
    }
    #[test]
    fn nla_mapping_roundtrip() {
        let strip = NlaStrip { start: 10.0, end: 60.0, act_start: 1.0,
            act_end: 26.0, scale: 2.0, reverse: false, user_time_curve: false };
        let m = nla_time_mapping_get(ChannelKind::Fcurve, false, true, true,
                                     false, Some(&strip));
        assert_eq!(m.apply(11.0), 30.0);
        assert_eq!(m.restore(30.0), 11.0);
        assert!(!nla_mapping_allowed(ChannelKind::Summary, false));
        assert!(!nla_mapping_allowed(ChannelKind::Fcurve, true));
        let rev = NlaStrip { reverse: true, ..strip };
        let m = nla_time_mapping_get(ChannelKind::Other, false, true, true,
                                     false, Some(&rev));
        assert_eq!(m.scale, -2.0);
        assert_eq!(m.offset, 60.0);
    }
    #[test]
    fn normalization_maps_to_unit_range() {
        let keys = vec![
            BezKey { frame: 1.0, value: 10.0, handle_left: (0.0, 10.0),
                     handle_right: (2.0, 10.0) },
            BezKey { frame: 11.0, value: 20.0, handle_left: (10.0, 20.0),
                     handle_right: (12.0, 20.0) },
        ];
        let mut prev = UnitMapping::default();
        let m = normalization_factor(&keys, None, unitconv::NORMALIZE,
                                     &mut prev, false);
        assert!((m.apply(10.0) + 1.0).abs() < 1e-6);
        assert!((m.apply(20.0) - 1.0).abs() < 1e-6);
        let frozen = normalization_factor(&[], None,
            unitconv::NORMALIZE | unitconv::NORMALIZE_FREEZE, &mut prev, false);
        assert_eq!(frozen, m);
    }
    #[test]
    fn unit_mapping_basics() {
        let mut u = UnitSettings::default();
        u.length_unit = 5; // cm
        assert!((unit_mapping_get(&u, PropertyUnit::Length, 0).scale - 100.0).abs() < 1e-4);
        u.rotation_degrees = true;
        let deg = unit_mapping_get(&u, PropertyUnit::Rotation, 0).scale;
        assert!((deg - 57.29578).abs() < 1e-4);
        let back = unit_mapping_get(&u, PropertyUnit::Rotation,
                                    unitconv::RESTORE).scale;
        assert!((deg * back - 1.0).abs() < 1e-6);
    }
    #[test]
    fn prev_next_and_center() {
        assert_eq!(find_prev_next_keyframes(&[1.0, 10.0, 20.0], 10.0),
                   (Some(1.0), Some(20.0)));
        let view = Rect { xmin: 0.0, ymin: 0.0, xmax: 100.0, ymax: 1.0 };
        assert_eq!(center_frame(view, 200.0).xmin, 150.0);
    }
}
