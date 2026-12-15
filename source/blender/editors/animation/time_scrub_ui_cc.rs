//! Time scrub UI: the playhead strip at the top of animation
//! editors — region rect, frame/time string, playhead dimensions
//! (box, stalk, tip, ghost), and draw/event logic recorded as
//! [`DrawAction`]s instead of immediate-mode GPU calls.

pub const ORIGINAL_PATH: &str = "source/blender/editors/animation/time_scrub_ui.cc";
pub const ORIGINAL_LINES: u32 = 443;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
impl RectI {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
    pub fn center_y(&self) -> i32 { (self.ymin + self.ymax) / 2 }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}
impl RectF {
    pub fn width(&self) -> f32 { self.xmax - self.xmin }
    pub fn height(&self) -> f32 { self.ymax - self.ymin }
}

/// Region stand-in: full region rect plus the scrub strip height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Region {
    pub rect: RectI,
    pub scrub_height: i32,
}
/// `ED_time_scrub_region_rect_get`: strip at the top of the region.
pub fn time_scrub_region_rect_get(region: &Region) -> RectI {
    RectI {
        xmin: region.rect.xmin,
        xmax: region.rect.xmax,
        ymin: region.rect.ymax - region.scrub_height,
        ymax: region.rect.ymax,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneTiming {
    pub fps: f32,
    pub fps_base: f32,
    pub frame_len: f32,
    pub current_frame: f32,
    pub display_seconds: bool,
}
impl SceneTiming {
    pub fn frames_per_second(&self) -> f32 {
        if self.fps_base > 0.0 { self.fps / self.fps_base } else { self.fps }
    }
}

/// `ED_time_scrub_frame_str_get`: frame number, or seconds with two
/// decimals when the scene displays time in seconds.
pub fn time_scrub_frame_str_get(scene: &SceneTiming, frame: f32) -> String {
    if scene.display_seconds {
        let frame_len = if scene.frame_len > 0.0 { scene.frame_len } else { 1.0 };
        let fps = scene.frames_per_second();
        let seconds = if fps > 0.0 { (frame / fps) / frame_len } else { 0.0 };
        format!("{seconds:.2}")
    } else {
        format!("{}", frame.round() as i64)
    }
}

/// Theme colours as RGBA, resolved by the caller from the theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrubTheme {
    pub background: [f32; 4],
    pub playhead: [f32; 4],
    pub playhead_outline: [f32; 4],
    pub text: [f32; 4],
    pub ghost: [f32; 4],
}
impl Default for ScrubTheme {
    fn default() -> Self {
        Self {
            background: [0.16, 0.16, 0.16, 1.0],
            playhead: [0.9, 0.35, 0.25, 1.0],
            playhead_outline: [0.1, 0.1, 0.1, 1.0],
            text: [1.0, 1.0, 1.0, 1.0],
            ghost: [0.9, 0.35, 0.25, 0.4],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawAction {
    Background { rect: RectI, color: [f32; 4] },
    Stalk { rect: RectF, color: [f32; 4], outline: [f32; 4], outline_width: f32 },
    Box { rect: RectF, corner_radius: f32, color: [f32; 4],
          outline: [f32; 4], outline_width: f32 },
    Tip { points: [[f32; 2]; 4], color: [f32; 4] },
    Text { x: f32, y: i32, text: String, color: [f32; 4] },
    GhostStalk { rect: RectF, color: [f32; 4] },
    ChannelSearchBackground { rect: RectI },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayheadDimensions {
    pub text_width: f32,
    pub outline_width: f32,
    pub stalk_rect: RectF,
    pub box_rect: RectF,
    pub tip_top: f32,
    pub tip_bottom: f32,
    pub tip_half_width: f32,
}

/// View2D stand-in: frame <-> region-x mapping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View2D {
    pub frame_at_xmin: f32,
    pub pixels_per_frame: f32,
    pub region_xmin: f32,
}
impl View2D {
    pub fn view_to_region_x(&self, frame: f32) -> f32 {
        self.region_xmin + (frame - self.frame_at_xmin) * self.pixels_per_frame
    }
    pub fn region_to_view_x(&self, x: f32) -> f32 {
        if self.pixels_per_frame.abs() < f32::EPSILON {
            self.frame_at_xmin
        } else {
            self.frame_at_xmin + (x - self.region_xmin) / self.pixels_per_frame
        }
    }
}

/// `get_playhead_dimensions`. `text_width` is measured by the caller
/// (font metrics live outside this file); `ui_scale` is UI_SCALE_FAC
/// and `pixel_size` is U.pixelsize.
pub fn get_playhead_dimensions(
    scrub_rect: &RectI,
    region_x: f32,
    text_width: f32,
    ui_scale: f32,
    pixel_size: f32,
) -> PlayheadDimensions {
    // Outline always at least one full pixel, for alignment.
    let outline_width = (ui_scale.round()).max(1.0);
    let text_padding = 4.0 * ui_scale;
    let box_min_width = 24.0 * ui_scale;
    let box_width = (text_width + 2.0 * text_padding).max(box_min_width);
    let box_margin = 2.0 * ui_scale;
    let stalk_rect = RectF {
        xmin: (region_x - pixel_size).floor() - outline_width,
        xmax: (region_x + pixel_size + 1.0).floor() + outline_width,
        ymin: scrub_rect.ymin as f32,
        ymax: scrub_rect.ymax as f32 - box_margin,
    };
    let box_rect = RectF {
        xmin: region_x - box_width / 2.0,
        xmax: region_x + box_width / 2.0 + 1.0,
        ymin: scrub_rect.ymin as f32 + box_margin - outline_width,
        ymax: (scrub_rect.ymax as f32 - box_margin + outline_width).ceil(),
    };
    PlayheadDimensions {
        text_width,
        outline_width,
        stalk_rect,
        box_rect,
        tip_top: box_rect.ymin + outline_width,
        tip_bottom: stalk_rect.ymax - outline_width,
        tip_half_width: 6.0 * ui_scale,
    }
}

pub fn get_centered_text_y(rect: &RectI, font_points: f32, ui_scale: f32) -> i32 {
    rect.center_y() - (font_points * ui_scale * 0.38) as i32
}

fn draw_background(rect: &RectI, theme: &ScrubTheme) -> DrawAction {
    DrawAction::Background { rect: *rect, color: theme.background }
}
fn draw_playhead_stalk(dim: &PlayheadDimensions, theme: &ScrubTheme) -> DrawAction {
    DrawAction::Stalk {
        rect: dim.stalk_rect,
        color: theme.playhead,
        outline: theme.playhead_outline,
        outline_width: dim.outline_width,
    }
}
fn draw_playhead_box(
    region_x: f32,
    frame_str: &str,
    scrub_rect: &RectI,
    dim: &PlayheadDimensions,
    theme: &ScrubTheme,
    ui_scale: f32,
    font_points: f32,
) -> Vec<DrawAction> {
    vec![
        DrawAction::Box {
            rect: dim.box_rect,
            corner_radius: 4.0 * ui_scale,
            color: theme.playhead,
            outline: theme.playhead_outline,
            outline_width: dim.outline_width,
        },
        DrawAction::Text {
            x: region_x - dim.text_width / 2.0,
            y: get_centered_text_y(scrub_rect, font_points, ui_scale),
            text: frame_str.to_string(),
            color: theme.text,
        },
    ]
}
fn draw_playhead_tip(region_x: f32, dim: &PlayheadDimensions, theme: &ScrubTheme) -> DrawAction {
    DrawAction::Tip {
        points: [
            [region_x - dim.tip_half_width, dim.tip_top],
            [region_x + dim.tip_half_width, dim.tip_top],
            [dim.stalk_rect.xmin + dim.outline_width, dim.tip_bottom],
            [dim.stalk_rect.xmax - dim.outline_width, dim.tip_bottom],
        ],
        color: theme.playhead,
    }
}

/// Ghost playhead (e.g. preview range / scrubbing preview frame).
pub fn draw_playhead_ghost(
    frame: f32,
    scene: &SceneTiming,
    view: &View2D,
    scrub_rect: &RectI,
    display_stalk: bool,
    theme: &ScrubTheme,
    ui_scale: f32,
    pixel_size: f32,
    measure_text: impl Fn(&str) -> f32,
) -> Vec<DrawAction> {
    let region_x = view.view_to_region_x(frame);
    if region_x < scrub_rect.xmin as f32 || region_x > scrub_rect.xmax as f32 {
        return Vec::new();
    }
    let frame_str = time_scrub_frame_str_get(scene, frame);
    let dim = get_playhead_dimensions(
        scrub_rect, region_x, measure_text(&frame_str), ui_scale, pixel_size);
    let mut actions = Vec::new();
    if display_stalk {
        actions.push(DrawAction::GhostStalk { rect: dim.stalk_rect, color: theme.ghost });
    }
    let mut ghost_theme = *theme;
    ghost_theme.playhead = theme.ghost;
    actions.extend(draw_playhead_box(
        region_x, &frame_str, scrub_rect, &dim, &ghost_theme, ui_scale, 11.0));
    actions
}

/// `draw_current_frame` / `ED_time_scrub_draw_current_frame`: the box
/// is clamped inside the region so the frame number stays readable
/// near the edges; the stalk stays at the true frame position.
pub fn draw_current_frame(
    scene: &SceneTiming,
    view: &View2D,
    scrub_rect: &RectI,
    theme: &ScrubTheme,
    ui_scale: f32,
    pixel_size: f32,
    measure_text: impl Fn(&str) -> f32,
) -> Vec<DrawAction> {
    let frame = scene.current_frame;
    let region_x = view.view_to_region_x(frame);
    let frame_str = time_scrub_frame_str_get(scene, frame);
    let text_width = measure_text(&frame_str);
    let dim = get_playhead_dimensions(scrub_rect, region_x, text_width, ui_scale, pixel_size);
    // Clamp box centre so the whole box remains inside the region.
    let half_box = dim.box_rect.width() / 2.0;
    let bound_left = scrub_rect.xmin as f32 + half_box;
    let bound_right = scrub_rect.xmax as f32 - half_box;
    let box_x = if bound_left > bound_right {
        (scrub_rect.xmin + scrub_rect.xmax) as f32 / 2.0
    } else {
        region_x.clamp(bound_left, bound_right)
    };
    let box_dim = get_playhead_dimensions(scrub_rect, box_x, text_width, ui_scale, pixel_size);
    let mut actions = vec![draw_playhead_stalk(&dim, theme)];
    actions.extend(draw_playhead_box(
        box_x, &frame_str, scrub_rect, &box_dim, theme, ui_scale, 11.0));
    actions.push(draw_playhead_tip(box_x, &box_dim, theme));
    actions
}

/// Full scrub strip draw: background + current frame (+ ghost).
pub fn time_scrub_draw(
    scene: &SceneTiming,
    view: &View2D,
    region: &Region,
    ghost_frame: Option<f32>,
    theme: &ScrubTheme,
    ui_scale: f32,
    pixel_size: f32,
    measure_text: impl Fn(&str) -> f32 + Copy,
) -> Vec<DrawAction> {
    let scrub_rect = time_scrub_region_rect_get(region);
    let mut actions = vec![draw_background(&scrub_rect, theme)];
    if let Some(ghost) = ghost_frame {
        actions.extend(draw_playhead_ghost(
            ghost, scene, view, &scrub_rect, true, theme, ui_scale, pixel_size, measure_text));
    }
    actions.extend(draw_current_frame(
        scene, view, &scrub_rect, theme, ui_scale, pixel_size, measure_text));
    actions
}

/// Clamp a scroller mask rect to the scrub strip.
pub fn time_scrub_clamp_scroller_mask(mask: RectI, scrub_rect: &RectI) -> RectI {
    RectI {
        xmin: mask.xmin.max(scrub_rect.xmin),
        xmax: mask.xmax.min(scrub_rect.xmax),
        ymin: mask.ymin.max(scrub_rect.ymin),
        ymax: mask.ymax.min(scrub_rect.ymax),
    }
}
pub fn time_scrub_event_in_region(region: &Region, mouse: (i32, i32)) -> bool {
    time_scrub_region_rect_get(region).contains(mouse.0, mouse.1)
}
/// Poll variant: also requires an editable scene / active area.
pub fn time_scrub_event_in_region_poll(
    region: &Region,
    mouse: (i32, i32),
    area_active: bool,
    scene_editable: bool,
) -> bool {
    area_active && scene_editable && time_scrub_event_in_region(region, mouse)
}
/// Frame a scrub event at `mouse_x` would jump to.
pub fn time_scrub_frame_at_mouse(view: &View2D, mouse_x: f32) -> f32 {
    view.region_to_view_x(mouse_x).round()
}
pub fn time_scrub_channel_search_draw(region: &Region) -> Vec<DrawAction> {
    vec![DrawAction::ChannelSearchBackground {
        rect: time_scrub_region_rect_get(region),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn region() -> Region {
        Region { rect: RectI { xmin: 0, xmax: 800, ymin: 0, ymax: 400 }, scrub_height: 24 }
    }
    fn scene() -> SceneTiming {
        SceneTiming { fps: 24.0, fps_base: 1.0, frame_len: 1.0,
                      current_frame: 48.0, display_seconds: false }
    }
    #[test]
    fn region_rect_and_frame_string() {
        let rect = time_scrub_region_rect_get(&region());
        assert_eq!((rect.ymin, rect.ymax), (376, 400));
        assert_eq!(time_scrub_frame_str_get(&scene(), 48.0), "48");
        let mut seconds = scene();
        seconds.display_seconds = true;
        assert_eq!(time_scrub_frame_str_get(&seconds, 48.0), "2.00");
        assert_eq!(time_scrub_frame_str_get(&seconds, 12.0), "0.50");
    }
    #[test]
    fn playhead_dimensions() {
        let rect = time_scrub_region_rect_get(&region());
        let dim = get_playhead_dimensions(&rect, 400.0, 20.0, 1.0, 1.0);
        assert_eq!(dim.outline_width, 1.0);
        assert!(dim.box_rect.width() >= 24.0);
        assert_eq!(dim.tip_half_width, 6.0);
        assert!(dim.stalk_rect.xmin < 400.0 && dim.stalk_rect.xmax > 400.0);
        // Wide text widens the box beyond the minimum.
        let wide = get_playhead_dimensions(&rect, 400.0, 100.0, 1.0, 1.0);
        assert!(wide.box_rect.width() > 100.0);
    }
    #[test]
    fn draw_actions_and_clamping() {
        let view = View2D { frame_at_xmin: 1.0, pixels_per_frame: 4.0, region_xmin: 0.0 };
        let theme = ScrubTheme::default();
        let actions = time_scrub_draw(&scene(), &view, &region(), Some(24.0),
                                      &theme, 1.0, 1.0, |s| s.len() as f32 * 7.0);
        assert!(matches!(actions[0], DrawAction::Background { .. }));
        assert!(actions.iter().any(|a| matches!(a, DrawAction::Text { text, .. } if text == "48")));
        assert!(actions.iter().any(|a| matches!(a, DrawAction::GhostStalk { .. })));
        // Playhead at far left: box clamped inside, stalk at true x.
        let mut edge = scene();
        edge.current_frame = 1.0;
        let actions = draw_current_frame(&edge, &view, &time_scrub_region_rect_get(&region()),
                                         &theme, 1.0, 1.0, |_| 20.0);
        let box_rect = actions.iter().find_map(|a| match a {
            DrawAction::Box { rect, .. } => Some(*rect),
            _ => None,
        }).unwrap();
        assert!(box_rect.xmin >= -1.0);
    }
    #[test]
    fn event_in_region_and_scrub_frame() {
        assert!(time_scrub_event_in_region(&region(), (100, 390)));
        assert!(!time_scrub_event_in_region(&region(), (100, 100)));
        assert!(!time_scrub_event_in_region_poll(&region(), (100, 390), false, true));
        let view = View2D { frame_at_xmin: 1.0, pixels_per_frame: 4.0, region_xmin: 0.0 };
        assert_eq!(time_scrub_frame_at_mouse(&view, 188.0), 48.0);
        let clamped = time_scrub_clamp_scroller_mask(
            RectI { xmin: -10, xmax: 900, ymin: 0, ymax: 500 },
            &time_scrub_region_rect_get(&region()));
        assert_eq!((clamped.xmin, clamped.xmax, clamped.ymin, clamped.ymax),
                   (0, 800, 376, 400));
    }
}
