//! Sequencer channel header layout: displayed range and row geometry.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_channels_draw.cc";
pub const ORIGINAL_LINES: u32 = 348;
pub const STATUS: &str = "written-partial: GPU/widget drawing, fonts and tooltips omitted";

/// Channel header layout inputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelDrawContext {
    pub region_height: f32, pub channel_height: f32, pub header_width: f32,
    pub view_min_y: f32, pub view_max_y: f32,
}
/// One channel row rectangle in region coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelRow { pub channel: i32, pub y_min: f32, pub y_max: f32, pub label: String }
/// Channels are 1-based; row height comes from the timeline channel height.
pub fn channel_y_range(channel: i32, channel_height: f32) -> (f32, f32) {
    let y_min = (channel - 1) as f32 * channel_height;
    (y_min, y_min + channel_height)
}
/// Range of channels intersecting the view, clamped to [1, max_channel].
pub fn displayed_channel_range(view_min_y: f32, view_max_y: f32, channel_height: f32,
    max_channel: i32) -> (i32, i32) {
    if channel_height <= 0.0 { return (1, 1); }
    let first = ((view_min_y / channel_height).floor() as i32 + 1).clamp(1, max_channel);
    let last = ((view_max_y / channel_height).ceil() as i32).clamp(first, max_channel);
    (first, last)
}
/// Default channel label when the channel has no custom name.
pub fn channel_label(channel: i32, custom_name: Option<&str>) -> String {
    match custom_name { Some(n) if !n.is_empty() => n.to_string(), _ => format!("Channel {channel}") }
}
/// Rows to draw for the visible range, bottom channel first.
pub fn draw_channel_rows(ctx: &ChannelDrawContext, max_channel: i32,
    names: &dyn Fn(i32) -> Option<String>) -> Vec<ChannelRow> {
    let (first, last) = displayed_channel_range(ctx.view_min_y, ctx.view_max_y,
        ctx.channel_height, max_channel);
    (first..=last).map(|channel| {
        let (y_min, y_max) = channel_y_range(channel, ctx.channel_height);
        ChannelRow{channel, y_min, y_max, label:channel_label(channel, names(channel).as_deref())}
    }).collect()
}
/// A channel being renamed shows a text field instead of its label.
pub fn channel_is_being_renamed(renaming_channel: Option<i32>, channel: i32) -> bool {
    renaming_channel == Some(channel)
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn ranges_and_labels(){
   assert_eq!(channel_y_range(1, 20.0), (0.0, 20.0));
   assert_eq!(displayed_channel_range(0.0, 55.0, 20.0, 32), (1, 3));
   assert_eq!(channel_label(2, None), "Channel 2");
   assert_eq!(channel_label(2, Some("Audio")), "Audio");
   assert!(channel_is_being_renamed(Some(2), 2));
 }
}
