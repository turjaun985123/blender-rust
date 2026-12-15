//! Sequencer drag-and-drop: drop polls by payload kind and drop placement.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_drag_drop.cc";
pub const ORIGINAL_LINES: u32 = 1095;
pub const STATUS: &str = "written-partial: dropbox drawing, audio/video prefetch jobs and file-handler dispatch omitted";

/// Payload kinds that can be dropped on the sequencer timeline/preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropKind { Movie, Sound, Image, Text, Scene, MovieClip, Mask, Color, Generic }
/// Operator each drop kind invokes on drop.
pub fn drop_operator(kind: DropKind) -> &'static str {
    match kind {
        DropKind::Movie => "SEQUENCER_OT_movie_strip_add",
        DropKind::Sound => "SEQUENCER_OT_sound_strip_add",
        DropKind::Image => "SEQUENCER_OT_image_strip_add",
        DropKind::Text => "SEQUENCER_OT_text_strip_add",
        DropKind::Scene => "SEQUENCER_OT_scene_strip_add",
        DropKind::MovieClip => "SEQUENCER_OT_movieclip_strip_add",
        DropKind::Mask => "SEQUENCER_OT_mask_strip_add",
        DropKind::Color => "SEQUENCER_OT_effect_strip_add",
        DropKind::Generic => "",
    }
}
fn extension(path: &str) -> String {
    path.rsplit('.').next().unwrap_or("").to_ascii_lowercase()
}
pub fn is_movie(path: &str) -> bool { matches!(extension(path).as_str(),
    "mp4"|"mov"|"mkv"|"avi"|"webm"|"mpg"|"mpeg"|"m4v") }
pub fn is_sound(path: &str) -> bool { matches!(extension(path).as_str(),
    "wav"|"mp3"|"ogg"|"flac"|"aac"|"aiff"|"opus") }
pub fn is_image(path: &str) -> bool { matches!(extension(path).as_str(),
    "png"|"jpg"|"jpeg"|"exr"|"tif"|"tiff"|"bmp"|"tga"|"webp") }
pub fn is_text(path: &str) -> bool { matches!(extension(path).as_str(), "txt"|"srt") }
/// Classify a dropped file path; `None` when no dropbox accepts it.
pub fn classify_path(path: &str) -> Option<DropKind> {
    if is_movie(path) { Some(DropKind::Movie) }
    else if is_sound(path) { Some(DropKind::Sound) }
    else if is_image(path) { Some(DropKind::Image) }
    else if is_text(path) { Some(DropKind::Text) }
    else { None }
}
/// Drop coordinates resolved from the mouse position in view space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeqDropCoords { pub frame: i32, pub channel: i32 }
pub fn drop_coords(view_x: f32, view_y: f32, channel_height: f32, max_channel: i32) -> SeqDropCoords {
    let channel = if channel_height > 0.0 {
        ((view_y / channel_height).floor() as i32 + 1).clamp(1, max_channel)
    } else { 1 };
    SeqDropCoords{frame: view_x.round() as i32, channel}
}
/// Drop poll: sequencer space, a classifiable payload, and (for the timeline)
/// the drop must land on a channel row.
pub fn drop_poll(has_sequencer: bool, kind: Option<DropKind>, in_timeline: bool) -> bool {
    has_sequencer && kind.is_some() && in_timeline
}
/// Preview drops accept media kinds but not text/scene payloads.
pub fn preview_drop_poll(kind: DropKind) -> bool {
    matches!(kind, DropKind::Movie | DropKind::Image | DropKind::Color)
}
/// Prefetch job data for audio/video drops (duration probing runs as a job).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropJobData { pub filepath: String, pub kind: DropKind, pub coords: SeqDropCoords }
pub fn make_drop_job(filepath: &str, coords: SeqDropCoords) -> Option<DropJobData> {
    classify_path(filepath).map(|kind| DropJobData{filepath:filepath.to_string(), kind, coords})
}
/// Dropbox registration entry points.
pub const DROPBOX_FUNCTIONS: &[&str] = &["sequencer_dropboxes", "sequencer_preview_dropboxes_add_to_lb"];
#[cfg(test)] mod tests { use super::*;
 #[test] fn classify_and_place(){
   assert_eq!(classify_path("/a/clip.MP4"), Some(DropKind::Movie));
   assert_eq!(classify_path("/a/song.wav"), Some(DropKind::Sound));
   assert_eq!(classify_path("/a/readme.md"), None);
   assert_eq!(drop_coords(10.4, 45.0, 20.0, 32), SeqDropCoords{frame:10, channel:3});
   assert!(preview_drop_poll(DropKind::Image)); assert!(!preview_drop_poll(DropKind::Text));
   assert_eq!(drop_operator(DropKind::Sound), "SEQUENCER_OT_sound_strip_add");
 }
}
