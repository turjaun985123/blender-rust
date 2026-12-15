//! Retiming overlay geometry: key diamonds, segment shading decisions
//! and speed labels, as pure layout functions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_retiming_draw.cc";
pub const ORIGINAL_LINES: u32 = 392;
pub const STATUS: &str = "written-partial: GPU quad submission, theme colours and text rendering omitted; overlay gating, key/segment geometry and label layout complete";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl RectF {
    pub fn width(&self) -> f32 { self.xmax - self.xmin }
    pub fn height(&self) -> f32 { self.ymax - self.ymin }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RetimingKey { pub timeline_frame: i32, pub selected: bool, pub fake: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct StripDraw {
    pub start: i32, pub end: i32, pub channel: i32,
    pub show_retiming_keys: bool, pub too_small: bool,
    pub keys: Vec<RetimingKey>,
}
pub const SEQ_TIMELINE_SHOW_STRIP_RETIMING: u32 = 1 << 4;

pub fn retiming_overlay_enabled(timeline_overlay_flags: u32) -> bool {
    timeline_overlay_flags & SEQ_TIMELINE_SHOW_STRIP_RETIMING != 0
}
pub fn can_draw_retiming(overlay_flags: u32, strip: &StripDraw) -> bool {
    retiming_overlay_enabled(overlay_flags) && strip.show_retiming_keys && !strip.too_small
}
pub fn retiming_key_size(ui_scale: f32) -> f32 { 8.0 * ui_scale }
/// Vertical centre of keys inside a channel row.
pub fn retiming_key_center(channel_bottom: f32, channel_height: f32) -> f32 {
    channel_bottom + channel_height * 0.5
}
pub fn strip_retiming_keys_box_get(
    strip: &StripDraw, frame_to_region_x: impl Fn(f32) -> f32,
    channel_bottom_px: i32, channel_top_px: i32,
) -> RectI {
    RectI {
        xmin: frame_to_region_x(strip.start as f32) as i32,
        xmax: frame_to_region_x(strip.end as f32) as i32,
        ymin: channel_bottom_px, ymax: channel_top_px,
    }
}
/// Diamond vertices for one key centred at (cx, cy).
pub fn retiming_key_diamond(cx: f32, cy: f32, size: f32) -> [[f32; 2]; 4] {
    let h = size * 0.5;
    [[cx, cy + h], [cx + h, cy], [cx, cy - h], [cx - h, cy]]
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyDrawItem { pub diamond: [[f32; 2]; 4], pub selected: bool, pub fake: bool }
pub fn sequencer_retiming_keys_draw(
    overlay_flags: u32, strip: &StripDraw,
    frame_to_x: impl Fn(f32) -> f32, center_y: f32, ui_scale: f32,
) -> Vec<KeyDrawItem> {
    if !can_draw_retiming(overlay_flags, strip) { return Vec::new(); }
    let size = retiming_key_size(ui_scale);
    strip.keys.iter().map(|k| KeyDrawItem {
        diamond: retiming_key_diamond(frame_to_x(k.timeline_frame as f32), center_y, size),
        selected: k.selected, fake: k.fake,
    }).collect()
}
/// Fake (implicit end) keys are drawn only when no real keys exist yet.
pub fn fake_keys_draw(strip: &StripDraw) -> bool {
    strip.show_retiming_keys && strip.keys.iter().all(|k| k.fake)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentDraw { pub rect: RectF, pub speed_percent: f32, pub freeze: bool }
pub fn sequencer_retiming_draw_segments(
    overlay_flags: u32, strip: &StripDraw, speeds: &[f32],
    bottom: f32, top: f32,
) -> Vec<SegmentDraw> {
    if !can_draw_retiming(overlay_flags, strip) { return Vec::new(); }
    strip.keys.windows(2).enumerate().map(|(i, pair)| {
        let speed = speeds.get(i).copied().unwrap_or(100.0);
        SegmentDraw {
            rect: RectF { xmin: pair[0].timeline_frame as f32, xmax: pair[1].timeline_frame as f32,
                          ymin: bottom, ymax: top },
            speed_percent: speed, freeze: speed == 0.0,
        }
    }).collect()
}
pub fn speed_label_str_get(speed_percent: f32) -> String {
    if speed_percent == 0.0 { return "Freeze".to_string(); }
    format!("{:.0}%", speed_percent)
}
pub fn speed_label_rect_get(segment: &SegmentDraw, text_width: f32, text_height: f32) -> Option<RectF> {
    if segment.rect.width() < text_width + 4.0 { return None; }
    let cx = (segment.rect.xmin + segment.rect.xmax) * 0.5;
    let cy = (segment.rect.ymin + segment.rect.ymax) * 0.5;
    Some(RectF { xmin: cx - text_width * 0.5, xmax: cx + text_width * 0.5,
                 ymin: cy - text_height * 0.5, ymax: cy + text_height * 0.5 })
}
pub fn sequencer_retiming_speed_labels_draw(
    overlay_flags: u32, strip: &StripDraw, speeds: &[f32], bottom: f32, top: f32,
) -> Vec<(String, RectF)> {
    sequencer_retiming_draw_segments(overlay_flags, strip, speeds, bottom, top)
        .iter()
        .filter_map(|seg| {
            let label = speed_label_str_get(seg.speed_percent);
            let w = label.len() as f32 * 7.0;
            speed_label_rect_get(seg, w, 12.0).map(|r| (label, r))
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn strip() -> StripDraw {
        StripDraw { start: 1, end: 101, channel: 1, show_retiming_keys: true, too_small: false,
            keys: vec![RetimingKey { timeline_frame: 1, selected: false, fake: false },
                       RetimingKey { timeline_frame: 101, selected: true, fake: false }] }
    }
    #[test] fn overlay_geometry() {
        let s = strip();
        assert!(can_draw_retiming(SEQ_TIMELINE_SHOW_STRIP_RETIMING, &s));
        assert!(!can_draw_retiming(0, &s));
        let keys = sequencer_retiming_keys_draw(SEQ_TIMELINE_SHOW_STRIP_RETIMING, &s, |f| f, 10.0, 1.0);
        assert_eq!(keys.len(), 2);
        assert_eq!(speed_label_str_get(0.0), "Freeze");
        assert_eq!(speed_label_str_get(150.0), "150%");
        let labels = sequencer_retiming_speed_labels_draw(SEQ_TIMELINE_SHOW_STRIP_RETIMING, &s, &[50.0], 0.0, 20.0);
        assert_eq!(labels[0].0, "50%");
    }
}
