//! Rust port of `source/blender/editors/animation/anim_filter_draw.cc`.
//!
//! Drawing the channel tree and the dopesheet key area: backdrop
//! colours per channel, keyframe shapes culled to the view, motion /
//! interpolation decoration lines between keys, and picking the
//! channel/key under the cursor.
//!
//! GPU immediate-mode and UI block execution are recorded as draw
//! actions; culling, geometry, colour selection and picking are real
//! logic over stand-in channels and view.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_draw.cc";
pub const ORIGINAL_LINES: u32 = 373;
pub const STATUS: &str = "written-partial: GPU immediate-mode submission, UI block/tree-view construction and theme resolution recorded as actions";

pub type Uchar4 = [u8; 4];
pub type Float4 = [f32; 4];

/// Theme slots consulted by this file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeColor {
    AnimActive,
    DopesheetChannelOb,
    DopesheetChannelSubOb,
    Group,
    Channel,
    LongKeySelect,
    LongKey,
    DopesheetIpoLine,
    DopesheetIpoConst,
    DopesheetIpoOther,
    KeyTypeKeyframe,
}

/// RNA source type of a channel, for the backdrop-colour rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RnaSourceType {
    None,
    Id,
    ActionSlot,
    ActionLayer,
    PoseBone,
    ActionGroup,
    GreasePencilLayerGroup,
    ShapeKey,
    Other,
}

/// `channel_color_from_rna_pointer` (also declared in the intern
/// header): theme slot for the source type, `None` = transparent.
pub fn channel_color_theme(source: RnaSourceType) -> Option<ThemeColor> {
    match source {
        RnaSourceType::None => Some(ThemeColor::AnimActive),
        RnaSourceType::Id => Some(ThemeColor::DopesheetChannelOb),
        RnaSourceType::ActionSlot | RnaSourceType::ActionLayer => {
            Some(ThemeColor::DopesheetChannelSubOb)
        }
        RnaSourceType::PoseBone
        | RnaSourceType::ActionGroup
        | RnaSourceType::GreasePencilLayerGroup
        | RnaSourceType::ShapeKey => Some(ThemeColor::Group),
        RnaSourceType::Other => None,
    }
}

pub fn channel_color_from_rna_pointer(
    source: RnaSourceType,
    resolve: impl Fn(ThemeColor) -> Uchar4,
) -> Uchar4 {
    channel_color_theme(source).map(resolve).unwrap_or([0, 0, 0, 0])
}

/// UI metrics the original reads from `ANIM_UI_get_*` / `UI_UNIT_Y`.
#[derive(Clone, Copy, Debug)]
pub struct UiMetrics {
    pub unit_y: f32,
    pub channel_step: f32,
    pub channel_skip: f32,
    pub channel_scale_factor: f32,
    pub key_size: f32,
    pub time_scrub_margin_y: f32,
}

impl Default for UiMetrics {
    fn default() -> Self {
        Self {
            unit_y: 20.0,
            channel_step: 24.0,
            channel_skip: 4.0,
            channel_scale_factor: 1.0,
            key_size: 8.0,
            time_scrub_margin_y: 12.0,
        }
    }
}

/// Recorded UI-block construction for `draw_channel_tree`.
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelTreeDraw {
    pub block_name: &'static str,
    pub layout_y_offset: f32,
    pub layout_width: i32,
    pub view_name: &'static str,
    pub row_height: f32,
    pub row_scale_y: f32,
    pub row_padding: f32,
    pub indent_scale: f32,
    pub allow_multiselect: bool,
    pub add_box: bool,
    pub actions: Vec<&'static str>,
}

/// `draw_channel_tree`: build the block/layout/tree-view parameters.
/// Block begin/resolve/align/end/draw are recorded in order.
pub fn draw_channel_tree(region_width: i32, metrics: &UiMetrics) -> ChannelTreeDraw {
    ChannelTreeDraw {
        block_name: "draw_channel_tree",
        layout_y_offset: -metrics.time_scrub_margin_y - metrics.channel_skip,
        layout_width: region_width,
        view_name: "channel_tree",
        row_height: metrics.unit_y,
        row_scale_y: metrics.channel_scale_factor,
        row_padding: metrics.channel_skip,
        indent_scale: 0.5,
        allow_multiselect: true,
        add_box: false,
        actions: vec![
            "block_begin(EmbossNone)",
            "block_layout(Vertical, Panel)",
            "block_add_view(channel_tree)",
            "TreeViewBuilder::build_tree_view",
            "block_layout_resolve",
            "block_align_end",
            "block_end",
            "block_draw",
        ],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpolationSummary {
    Linear,
    Constant,
    Bezier,
    Mixed,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyframeHandleSummary {
    None,
    Both,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyframeExtremeSummary {
    Mixed,
    Maximum,
    Minimum,
}

/// One keyframe datapoint in scene time.
#[derive(Clone, Copy, Debug)]
pub struct KeyPoint {
    pub frame: f32,
    pub is_selected: bool,
    pub has_motion: bool,
    pub interpolation: InterpolationSummary,
    pub key_type: i32,
    pub handle_type: KeyframeHandleSummary,
    pub extreme_type: KeyframeExtremeSummary,
}

impl KeyPoint {
    pub fn new(frame: f32) -> Self {
        Self {
            frame,
            is_selected: false,
            has_motion: true,
            interpolation: InterpolationSummary::Bezier,
            key_type: 0,
            handle_type: KeyframeHandleSummary::None,
            extreme_type: KeyframeExtremeSummary::Mixed,
        }
    }
}

/// Stand-in channel with datapoints.
#[derive(Clone, Debug)]
pub struct DrawChannel {
    pub label: String,
    pub is_data: bool,
    pub source: RnaSourceType,
    pub collapsed: bool,
    pub children: Vec<DrawChannel>,
    pub datapoints: Vec<KeyPoint>,
}

impl DrawChannel {
    pub fn data(label: impl Into<String>, datapoints: Vec<KeyPoint>) -> Self {
        Self {
            label: label.into(),
            is_data: true,
            source: RnaSourceType::Other,
            collapsed: false,
            children: Vec::new(),
            datapoints,
        }
    }
    pub fn summary(label: impl Into<String>, children: Vec<DrawChannel>) -> Self {
        Self {
            label: label.into(),
            is_data: false,
            source: RnaSourceType::None,
            collapsed: false,
            children,
            datapoints: Vec::new(),
        }
    }
    /// Closest datapoint to `frame` inside `range` (inclusive).
    pub fn closest_datapoint(&self, frame: f32, range: (f32, f32)) -> Option<&KeyPoint> {
        self.datapoints
            .iter()
            .filter(|p| p.frame >= range.0 && p.frame <= range.1)
            .min_by(|a, b| {
                (a.frame - frame).abs().partial_cmp(&(b.frame - frame).abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }
}

/// View2D stand-in: current view rect plus mask size.
#[derive(Clone, Copy, Debug)]
pub struct View2d {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
    pub mask_width: i32,
    pub mask_height: i32,
}

impl View2d {
    /// Top of the first channel row (`ANIM_UI_get_first_channel_top`
    /// stand-in: supplied by the caller in the real system).
    pub fn first_channel_top(&self, metrics: &UiMetrics) -> f32 {
        self.ymax - metrics.channel_skip
    }
    /// Row index for a view-space Y (`ANIM_UI_get_channel_index`).
    pub fn channel_index(&self, metrics: &UiMetrics, view_y: f32) -> i32 {
        ((self.first_channel_top(metrics) - view_y) / metrics.channel_step).floor() as i32
    }
}

/// `DrawSettings`: line heights and theme colours. The mixed
/// interpolation colour is the keyframe colour at half alpha.
#[derive(Clone, Copy, Debug)]
pub struct DrawSettings {
    pub motion_line_height: f32,
    pub interpolation_line_height: f32,
    pub sel: Float4,
    pub unsel: Float4,
    pub ipo_linear: Float4,
    pub ipo_constant: Float4,
    pub ipo_other: Float4,
    pub ipo_mix: Float4,
}

impl DrawSettings {
    pub fn new(metrics: &UiMetrics, resolve: impl Fn(ThemeColor) -> Float4) -> Self {
        let mut ipo_mix = resolve(ThemeColor::KeyTypeKeyframe);
        ipo_mix[3] *= 0.5;
        Self {
            motion_line_height: metrics.key_size,
            interpolation_line_height: 0.1 * metrics.unit_y,
            sel: resolve(ThemeColor::LongKeySelect),
            unsel: resolve(ThemeColor::LongKey),
            ipo_linear: resolve(ThemeColor::DopesheetIpoLine),
            ipo_constant: resolve(ThemeColor::DopesheetIpoConst),
            ipo_other: resolve(ThemeColor::DopesheetIpoOther),
            ipo_mix,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct KeyDrawSettings {
    pub show_summary: bool,
    pub draw_handle_types: bool,
    pub draw_extremes: bool,
}

/// `eKeyframeHandleDrawOpts` values match the summary enum.
pub fn draw_type_from_handle_summary(summary: KeyframeHandleSummary) -> i32 {
    summary as i32
}

/// Mixed extremes draw as none.
pub fn draw_type_from_extreme_summary(summary: KeyframeExtremeSummary) -> i32 {
    match summary {
        KeyframeExtremeSummary::Mixed => 0,    // KEYFRAME_EXTREME_NONE
        KeyframeExtremeSummary::Maximum => 1,  // KEYFRAME_EXTREME_MAX
        KeyframeExtremeSummary::Minimum => 2,  // KEYFRAME_EXTREME_MIN
    }
}

/// One recorded keyframe-shape draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyDraw {
    pub frame: f32,
    pub y: f32,
    pub size: f32,
    pub selected: bool,
    pub key_type: i32,
    pub handle_draw: i32,
    pub extreme_draw: i32,
}

/// `draw_channel_keys`: binary-search culling to
/// `[xmin - key_size, xmax + key_size]`, then one shape per key.
/// Datapoints are assumed sorted by frame, as in the original.
pub fn draw_channel_keys(
    channel: &DrawChannel,
    y: f32,
    v2d: &View2d,
    metrics: &UiMetrics,
    settings: &KeyDrawSettings,
) -> Vec<KeyDraw> {
    let points = &channel.datapoints;
    if points.is_empty() {
        return Vec::new();
    }
    let start = points.partition_point(|p| p.frame < v2d.xmin - metrics.key_size);
    let end = points.partition_point(|p| p.frame <= v2d.xmax + metrics.key_size);
    if start >= end {
        return Vec::new();
    }
    points[start..end]
        .iter()
        .map(|point| KeyDraw {
            frame: point.frame,
            y,
            size: metrics.key_size,
            selected: point.is_selected,
            key_type: point.key_type,
            handle_draw: if settings.draw_handle_types {
                draw_type_from_handle_summary(point.handle_type)
            } else {
                0
            },
            extreme_draw: if settings.draw_extremes {
                draw_type_from_extreme_summary(point.extreme_type)
            } else {
                0
            },
        })
        .collect()
}

/// One recorded decoration box (motion hold or interpolation line).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecorationBox {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
    pub radius: f32,
    pub color: Float4,
    pub is_motion_hold: bool,
}

/// `draw_channel_decorations`: for each key except the last, a hold
/// box when the key has no motion, plus an interpolation-coloured
/// line for linear/constant/mixed summaries. Boxes outside the view
/// horizontally are skipped.
pub fn draw_channel_decorations(
    channel: &DrawChannel,
    y: f32,
    settings: &DrawSettings,
    v2d: &View2d,
) -> Vec<DecorationBox> {
    let points = &channel.datapoints;
    if points.len() < 2 {
        return Vec::new();
    }
    let mut boxes = Vec::new();
    for i in 0..points.len() - 1 {
        let point = &points[i];
        let (xmin, xmax) = (point.frame, points[i + 1].frame);
        if xmax < v2d.xmin || xmin > v2d.xmax {
            continue;
        }
        if !point.has_motion {
            boxes.push(DecorationBox {
                xmin,
                xmax,
                ymin: y - settings.motion_line_height / 2.0,
                ymax: y + settings.motion_line_height / 2.0,
                radius: 3.0,
                color: if point.is_selected { settings.sel } else { settings.unsel },
                is_motion_hold: true,
            });
        }
        let color = match point.interpolation {
            InterpolationSummary::Linear => Some(settings.ipo_linear),
            InterpolationSummary::Constant => Some(settings.ipo_constant),
            InterpolationSummary::Mixed => Some(settings.ipo_mix),
            _ => None,
        };
        if let Some(color) = color {
            boxes.push(DecorationBox {
                xmin,
                xmax,
                ymin: y - settings.interpolation_line_height / 2.0,
                ymax: y + settings.interpolation_line_height / 2.0,
                radius: 3.0,
                color,
                is_motion_hold: false,
            });
        }
    }
    boxes
}

pub fn is_channel_visible(v2d: &View2d, row_top: f32, channel_step: f32) -> bool {
    row_top > v2d.ymin && row_top - channel_step < v2d.ymax
}

/// Flatten expanded rows: (channel, row_index), honouring collapse
/// and whether the root summary itself is shown.
fn expanded_rows<'a>(
    root: &'a DrawChannel,
    visit_root: bool,
) -> Vec<(&'a DrawChannel, i32)> {
    fn walk<'a>(ch: &'a DrawChannel, rows: &mut Vec<(&'a DrawChannel, i32)>) {
        let index = rows.len() as i32;
        rows.push((ch, index));
        if !ch.is_data && !ch.collapsed {
            for child in &ch.children {
                walk(child, rows);
            }
        }
    }
    let mut rows = Vec::new();
    if visit_root {
        walk(root, &mut rows);
    } else if !root.is_data {
        for child in &root.children {
            walk(child, &mut rows);
        }
    }
    rows
}

/// One recorded backdrop rectangle for a channel row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowBackdrop {
    pub row_index: i32,
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
    pub color: Uchar4,
}

/// Result of `draw_dopesheet_key_area`: backdrops, decorations and
/// keys for every visible expanded row, plus GPU state actions.
#[derive(Clone, Debug, Default)]
pub struct DopesheetKeyAreaDraw {
    pub backdrops: Vec<RowBackdrop>,
    pub decorations: Vec<DecorationBox>,
    pub keys: Vec<KeyDraw>,
    pub actions: Vec<&'static str>,
}

pub fn draw_dopesheet_key_area(
    root: &DrawChannel,
    v2d: &View2d,
    metrics: &UiMetrics,
    key_settings: &KeyDrawSettings,
    settings: &DrawSettings,
    resolve: impl Fn(ThemeColor) -> Uchar4,
) -> DopesheetKeyAreaDraw {
    let mut draw = DopesheetKeyAreaDraw::default();
    let first_channel = v2d.first_channel_top(metrics);
    let rows = expanded_rows(root, key_settings.show_summary);

    draw.actions.push("GPU_blend(ALPHA)");
    for (channel, row_index) in &rows {
        let row_top = first_channel - *row_index as f32 * metrics.channel_step;
        if !is_channel_visible(v2d, row_top, metrics.channel_step) {
            continue;
        }
        // Data channels always use TH_CHANNEL, overriding the
        // source-derived colour.
        let color = if channel.is_data {
            resolve(ThemeColor::Channel)
        } else {
            channel_color_from_rna_pointer(channel.source, &resolve)
        };
        draw.backdrops.push(RowBackdrop {
            row_index: *row_index,
            xmin: v2d.xmin,
            xmax: v2d.xmax,
            ymin: row_top - metrics.channel_step + metrics.channel_skip / 2.0,
            ymax: row_top - metrics.channel_skip / 2.0,
            color,
        });
    }
    draw.actions.push("GPU_blend(NONE)");

    for (channel, row_index) in &rows {
        let row_top = first_channel - *row_index as f32 * metrics.channel_step;
        if is_channel_visible(v2d, row_top, metrics.channel_step) {
            let row_center = row_top - metrics.channel_step / 2.0;
            draw.decorations
                .extend(draw_channel_decorations(channel, row_center, settings, v2d));
            draw.keys
                .extend(draw_channel_keys(channel, row_center, v2d, metrics, key_settings));
        }
    }
    draw
}

/// Channel at an expanded-row index, or `None` out of range.
pub fn get_channel_by_index<'a>(
    root: &'a DrawChannel,
    visit_root: bool,
    index: i32,
) -> Option<&'a DrawChannel> {
    if index < 0 {
        return None;
    }
    expanded_rows(root, visit_root)
        .into_iter()
        .find(|(_, row)| *row == index)
        .map(|(ch, _)| ch)
}

/// `dopesheet_key_area_closest_to_pos`: channel under the cursor and
/// its closest key within half a key-size (region pixels converted
/// through the view). Region->view conversion is supplied by the
/// caller, as `view2d_region_to_view_*` would compute it.
pub fn dopesheet_key_area_closest_to_pos<'a>(
    root: &'a DrawChannel,
    v2d: &View2d,
    metrics: &UiMetrics,
    visit_root: bool,
    cursor_view_x: f32,
    cursor_view_y: f32,
    select_range: (f32, f32),
) -> Option<(&'a DrawChannel, Option<&'a KeyPoint>)> {
    let index = v2d.channel_index(metrics, cursor_view_y);
    let channel = get_channel_by_index(root, visit_root, index)?;
    let closest = channel.closest_datapoint(cursor_view_x, select_range);
    Some((channel, closest))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v2d() -> View2d {
        View2d { xmin: 0.0, xmax: 100.0, ymin: -200.0, ymax: 0.0, mask_width: 800, mask_height: 200 }
    }

    #[test]
    fn tree_draw_parameters() {
        let metrics = UiMetrics::default();
        let draw = draw_channel_tree(300, &metrics);
        assert_eq!(draw.view_name, "channel_tree");
        assert_eq!(draw.row_height, metrics.unit_y);
        assert_eq!(draw.indent_scale, 0.5);
        assert!(draw.allow_multiselect);
        assert_eq!(draw.layout_y_offset, -16.0);
    }

    #[test]
    fn key_culling_uses_key_size_margin() {
        let metrics = UiMetrics::default();
        let channel = DrawChannel::data(
            "loc",
            vec![KeyPoint::new(-20.0), KeyPoint::new(-4.0), KeyPoint::new(50.0),
                 KeyPoint::new(104.0), KeyPoint::new(120.0)],
        );
        let keys = draw_channel_keys(&channel, 0.0, &v2d(), &metrics, &KeyDrawSettings::default());
        let frames: Vec<f32> = keys.iter().map(|k| k.frame).collect();
        assert_eq!(frames, vec![-4.0, 50.0, 104.0]);
    }

    #[test]
    fn decorations_for_hold_and_interpolation() {
        let metrics = UiMetrics::default();
        let settings = DrawSettings::new(&metrics, |_| [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(settings.ipo_mix[3], 0.5);
        let mut hold = KeyPoint::new(0.0);
        hold.has_motion = false;
        hold.interpolation = InterpolationSummary::Constant;
        let channel = DrawChannel::data("loc", vec![hold, KeyPoint::new(10.0)]);
        let boxes = draw_channel_decorations(&channel, 0.0, &settings, &v2d());
        assert_eq!(boxes.len(), 2);
        assert!(boxes[0].is_motion_hold);
        assert!(!boxes[1].is_motion_hold);
        // Single key: no decorations.
        let single = DrawChannel::data("x", vec![KeyPoint::new(0.0)]);
        assert!(draw_channel_decorations(&single, 0.0, &settings, &v2d()).is_empty());
    }

    #[test]
    fn key_area_rows_and_picking() {
        let metrics = UiMetrics::default();
        let settings = DrawSettings::new(&metrics, |_| [0.0; 4]);
        let root = DrawChannel::summary(
            "Summary",
            vec![
                DrawChannel::data("a", vec![KeyPoint::new(10.0), KeyPoint::new(20.0)]),
                DrawChannel::data("b", vec![KeyPoint::new(30.0)]),
            ],
        );
        let draw = draw_dopesheet_key_area(
            &root, &v2d(), &metrics, &KeyDrawSettings::default(), &settings, |_| [7, 7, 7, 255],
        );
        assert_eq!(draw.backdrops.len(), 2);
        assert_eq!(draw.keys.len(), 3);
        assert!(draw.backdrops.iter().all(|b| b.color == [7, 7, 7, 255]));

        // Cursor over first row, near frame 19: closest key is 20.
        let view = v2d();
        let y = view.first_channel_top(&metrics) - metrics.channel_step / 2.0;
        let (channel, key) = dopesheet_key_area_closest_to_pos(
            &root, &view, &metrics, false, 19.0, y, (15.0, 23.0),
        )
        .unwrap();
        assert_eq!(channel.label, "a");
        assert_eq!(key.unwrap().frame, 20.0);
        // Far below the rows: no channel.
        assert!(dopesheet_key_area_closest_to_pos(
            &root, &view, &metrics, false, 19.0, -10_000.0, (15.0, 23.0),
        )
        .is_none());
    }
}
