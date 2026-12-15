//! Time-scrub UI strip shared by animation editors: current-frame
//! playhead drawing, scrub bar geometry, scroller-mask clamping,
//! event-in-region polling, channel-search placement, region rect,
//! and frame/second label formatting. Drawing is recorded as
//! actions; geometry and formatting are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_time_scrub_ui.hh";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: GPU scrub-bar drawing recorded as actions";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
}

pub const TIME_SCRUB_HEIGHT_PX: i32 = 24;

#[derive(Clone, Debug, PartialEq)]
pub enum TimeScrubAction {
    DrawCurrentFrame { x_px: i32, label: String, display_stalk: bool },
    DrawScrubBar { rect: Rcti, base: i32, discrete_frames: bool },
    DrawChannelSearch { rect: Rcti },
}

/// The scrub strip occupies the top `TIME_SCRUB_HEIGHT_PX` of a region
/// (below an optional header), full width.
pub fn time_scrub_region_rect(region: Rcti, header_height_px: i32) -> Rcti {
    let ymax = region.ymax - header_height_px.max(0);
    Rcti { xmin: region.xmin, xmax: region.xmax,
        ymin: (ymax - TIME_SCRUB_HEIGHT_PX).max(region.ymin), ymax }
}

/// Keep the scroller mask inside sane bounds: non-negative origin and
/// at least one pixel tall/wide.
pub fn time_scrub_clamp_scroller_mask(mask: Rcti) -> Rcti {
    let xmin = mask.xmin.max(0);
    let ymin = mask.ymin.max(0);
    Rcti { xmin, ymin,
        xmax: mask.xmax.max(xmin + 1), ymax: mask.ymax.max(ymin + 1) }
}

pub fn time_scrub_event_in_region(scrub_rect: Rcti, event_xy: (i32, i32)) -> bool {
    scrub_rect.contains(event_xy.0, event_xy.1)
}

/// Poll variant: the window/area/region must exist and the event must
/// land in the scrub strip of an animation-capable editor.
pub fn time_scrub_event_in_region_poll(has_window: bool, has_area: bool,
                                       scrub_rect: Option<Rcti>,
                                       event_xy: (i32, i32)) -> bool {
    has_window && has_area
        && scrub_rect.map(|r| time_scrub_event_in_region(r, event_xy)).unwrap_or(false)
}

/// Frame <-> pixel mapping for the scrub strip over a view range.
#[derive(Clone, Copy, Debug)]
pub struct ScrubMapping {
    pub rect: Rcti,
    pub view_start: f32,
    pub view_end: f32,
}
impl ScrubMapping {
    pub fn frame_to_x(&self, frame: f32) -> i32 {
        let span = (self.view_end - self.view_start).max(1.0);
        let t = ((frame - self.view_start) / span).clamp(0.0, 1.0);
        self.rect.xmin + (t * self.rect.width() as f32).round() as i32
    }
    pub fn x_to_frame(&self, x: i32, discrete: bool) -> f32 {
        let width = self.rect.width().max(1) as f32;
        let t = ((x - self.rect.xmin) as f32 / width).clamp(0.0, 1.0);
        let frame = self.view_start + t * (self.view_end - self.view_start).max(1.0);
        if discrete { frame.round() } else { frame }
    }
}

pub fn time_scrub_frame_str(display_seconds: bool, frame: f32, fps: f32) -> String {
    if display_seconds && fps > 0.0 {
        let seconds = frame / fps;
        let sign = if seconds < 0.0 { "-" } else { "" };
        let total = seconds.abs();
        let minutes = (total / 60.0).floor() as i32;
        let secs = total - minutes as f32 * 60.0;
        if minutes > 0 {
            format!("{}{}:{:05.2}", sign, minutes, secs)
        } else {
            format!("{}{:.2}s", sign, secs)
        }
    } else if (frame - frame.round()).abs() < 0.001 {
        format!("{}", frame.round() as i32)
    } else {
        format!("{:.1}", frame)
    }
}

pub fn time_scrub_draw_current_frame(mapping: &ScrubMapping, frame: f32,
                                     display_seconds: bool, fps: f32,
                                     display_stalk: bool, clamp_playhead: bool)
                                     -> Option<TimeScrubAction> {
    let in_view = frame >= mapping.view_start && frame <= mapping.view_end;
    if !in_view && !clamp_playhead { return None; }
    Some(TimeScrubAction::DrawCurrentFrame {
        x_px: mapping.frame_to_x(frame),
        label: time_scrub_frame_str(display_seconds, frame, fps),
        display_stalk,
    })
}

pub fn time_scrub_draw(rect: Rcti, discrete_frames: bool, base: i32) -> TimeScrubAction {
    TimeScrubAction::DrawScrubBar { rect, base: base.max(1), discrete_frames }
}

/// Channel search box sits at the right end of the scrub strip.
pub fn time_scrub_channel_search_rect(scrub_rect: Rcti, search_width_px: i32) -> Rcti {
    let width = search_width_px.clamp(0, scrub_rect.width());
    Rcti { xmin: scrub_rect.xmax - width, xmax: scrub_rect.xmax,
        ymin: scrub_rect.ymin, ymax: scrub_rect.ymax }
}
pub fn time_scrub_channel_search_draw(scrub_rect: Rcti, search_width_px: i32) -> TimeScrubAction {
    TimeScrubAction::DrawChannelSearch {
        rect: time_scrub_channel_search_rect(scrub_rect, search_width_px) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping_round_trip_and_labels() {
        let rect = Rcti { xmin: 0, xmax: 200, ymin: 100, ymax: 124 };
        let map = ScrubMapping { rect, view_start: 0.0, view_end: 100.0 };
        assert_eq!(map.frame_to_x(50.0), 100);
        assert_eq!(map.x_to_frame(100, true), 50.0);
        assert_eq!(time_scrub_frame_str(false, 42.0, 24.0), "42");
        assert_eq!(time_scrub_frame_str(true, 48.0, 24.0), "2.00s");
        assert_eq!(time_scrub_frame_str(true, 24.0 * 65.0, 24.0), "1:05.00");
    }
    #[test]
    fn clamp_and_poll() {
        let clamped = time_scrub_clamp_scroller_mask(
            Rcti { xmin: -5, xmax: -1, ymin: 3, ymax: 3 });
        assert_eq!(clamped, Rcti { xmin: 0, xmax: 1, ymin: 3, ymax: 4 });
        assert!(!time_scrub_event_in_region_poll(true, true, None, (0, 0)));
    }
}
