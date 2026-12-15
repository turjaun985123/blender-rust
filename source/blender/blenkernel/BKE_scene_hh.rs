//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_scene.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Scene API: frame/time, playback range, render settings helpers,
//! multiview, markers, orientation slots, duplication.
//! Omissions: depsgraph update, collections/view-layer storage and
//! render engine queries (name-based checks only).

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_scene.hh";
pub const ORIGINAL_LINES: u32 = 370;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ESceneCopyMethod { New = 0, Empty = 1, LinkCollection = 2, Full = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScenePlaybackRange { pub start_frame: i32, pub end_frame: i32 }
impl ScenePlaybackRange {
    pub fn contains(&self, frame: i32) -> bool {
        frame >= self.start_frame && frame <= self.end_frame
    }
    pub fn clamp(&self, frame: i32) -> i32 { frame.clamp(self.start_frame, self.end_frame) }
}
#[derive(Clone, Debug, Default)]
pub struct SceneMarker { pub name: String, pub frame: i32, pub camera_name: Option<String> }
#[derive(Clone, Debug, Default)]
pub struct RenderView { pub name: String, pub suffix: String, pub use_view: bool }
#[derive(Clone, Debug)]
pub struct SceneRecord {
    pub name: String,
    pub frame_current: f32,
    pub frame_start: i32,
    pub frame_end: i32,
    pub preview_start: i32,
    pub preview_end: i32,
    pub use_preview_range: bool,
    pub fps: i32,
    pub fps_base: f32,
    pub camera_name: Option<String>,
    pub object_names: Vec<String>,
    pub selected_object_names: Vec<String>,
    pub view_layer_names: Vec<String>,
    pub markers: Vec<SceneMarker>,
    pub render_views: Vec<RenderView>,
    pub use_multiview: bool,
    pub render_engine: String,
    pub resolution_x: i32,
    pub resolution_y: i32,
    pub resolution_percentage: i32,
    pub threads: i32,
    pub orientation_slots: Vec<i32>,
    pub has_rigidbody_world: bool,
    pub use_shading_nodes_custom: bool,
    pub unit_scale_length: f32,
}
impl Default for SceneRecord {
    fn default() -> Self {
        Self { name: "Scene".into(), frame_current: 1.0, frame_start: 1, frame_end: 250,
            preview_start: 1, preview_end: 250, use_preview_range: false,
            fps: 24, fps_base: 1.0, camera_name: None, object_names: Vec::new(),
            selected_object_names: Vec::new(), view_layer_names: vec!["ViewLayer".into()],
            markers: Vec::new(), render_views: Vec::new(), use_multiview: false,
            render_engine: "BLENDER_EEVEE_NEXT".into(),
            resolution_x: 1920, resolution_y: 1080, resolution_percentage: 100,
            threads: 0, orientation_slots: vec![0, 0, 0],
            has_rigidbody_world: false, use_shading_nodes_custom: false,
            unit_scale_length: 1.0 }
    }
}
impl SceneRecord {
    pub fn add(name: &str) -> Self { Self { name: name.into(), ..Default::default() } }
    pub fn duplicate(&self, method: ESceneCopyMethod, new_name: &str) -> Self {
        let mut copy = match method {
            ESceneCopyMethod::New | ESceneCopyMethod::Full => self.clone(),
            ESceneCopyMethod::Empty => Self::add(new_name),
            ESceneCopyMethod::LinkCollection => {
                let mut c = Self::add(new_name);
                c.object_names = self.object_names.clone();
                c
            }
        };
        copy.name = new_name.into();
        copy
    }
    pub fn can_be_removed(&self, scene_count: usize) -> bool { scene_count > 1 }
    pub fn object_find(&self, name: &str) -> Option<usize> {
        self.object_names.iter().position(|n| n == name)
    }
    pub fn has_view_layer(&self, name: &str) -> bool {
        self.view_layer_names.iter().any(|n| n == name)
    }
    pub fn frame_get(&self) -> f32 { self.frame_current }
    pub fn frame_set(&mut self, frame: f32) { self.frame_current = frame; }
    pub fn frame_to_ctime(&self, frame: i32) -> f32 {
        frame as f32 * self.fps_base / self.fps.max(1) as f32
    }
    pub fn ctime_get(&self) -> f32 { self.frame_to_ctime(self.frame_current as i32) }
    pub fn frame_snap_by_seconds(&self, interval_seconds: f64, frame: f32) -> f32 {
        let frames_per_interval = interval_seconds * self.fps as f64 / self.fps_base as f64;
        if frames_per_interval <= 0.0 { return frame; }
        ((frame as f64 / frames_per_interval).round() * frames_per_interval) as f32
    }
    pub fn get_playback_range(&self) -> ScenePlaybackRange {
        if self.use_preview_range {
            ScenePlaybackRange { start_frame: self.preview_start.min(self.preview_end),
                                 end_frame: self.preview_start.max(self.preview_end) }
        } else {
            ScenePlaybackRange { start_frame: self.frame_start.min(self.frame_end),
                                 end_frame: self.frame_start.max(self.frame_end) }
        }
    }
    pub fn frame_clamp_for_playback(&mut self, _is_playing_forward: bool) {
        let range = self.get_playback_range();
        self.frame_current = (self.frame_current as i32).clamp(
            range.start_frame, range.end_frame) as f32;
    }
    pub fn camera_switch_find(&self) -> Option<&SceneMarker> {
        let frame = self.frame_current as i32;
        self.markers.iter().filter(|m| m.camera_name.is_some() && m.frame <= frame)
            .max_by_key(|m| m.frame)
    }
    pub fn find_marker_name(&self, frame: i32) -> Option<&str> {
        self.markers.iter().find(|m| m.frame == frame).map(|m| m.name.as_str())
    }
    pub fn find_last_marker_name(&self, frame: i32) -> Option<&str> {
        self.markers.iter().filter(|m| m.frame <= frame)
            .max_by_key(|m| m.frame).map(|m| m.name.as_str())
    }
    pub fn orientation_slot_get(&self, slot_index: usize) -> Option<i32> {
        self.orientation_slots.get(slot_index).copied()
    }
    pub fn orientation_slot_set_index(&mut self, slot_index: usize, orientation: i32) {
        if let Some(slot) = self.orientation_slots.get_mut(slot_index) { *slot = orientation; }
    }
    pub fn uses_blender_eevee(&self) -> bool { self.render_engine.contains("EEVEE") }
    pub fn uses_blender_workbench(&self) -> bool { self.render_engine.contains("WORKBENCH") }
    pub fn uses_cycles(&self) -> bool { self.render_engine == "CYCLES" }
    pub fn use_shading_nodes_custom(&self) -> bool { self.use_shading_nodes_custom }
    pub fn check_rigidbody_active(&self) -> bool { self.has_rigidbody_world }
    pub fn render_resolution(&self) -> (i32, i32) {
        (self.resolution_x * self.resolution_percentage / 100,
         self.resolution_y * self.resolution_percentage / 100)
    }
    pub fn render_preview_pixel_size(&self) -> i32 {
        (self.resolution_percentage / 25).max(1)
    }
    pub fn num_threads(&self, system_threads: i32) -> i32 {
        if self.threads > 0 { self.threads } else { system_threads.max(1) }
    }
    pub fn add_render_view(&mut self, name: &str, suffix: &str) {
        self.render_views.push(RenderView { name: name.into(), suffix: suffix.into(),
                                            use_view: true });
    }
    pub fn remove_render_view(&mut self, name: &str) -> bool {
        let before = self.render_views.len();
        self.render_views.retain(|v| v.name != name);
        self.render_views.len() != before
    }
    pub fn multiview_is_stereo3d(&self) -> bool {
        self.use_multiview && self.render_views.iter().filter(|v| v.use_view).count() >= 2
    }
    pub fn multiview_num_views_get(&self) -> usize {
        self.render_views.iter().filter(|v| v.use_view).count()
    }
    pub fn multiview_render_view_findindex(&self, name: &str) -> Option<usize> {
        self.render_views.iter().position(|v| v.name == name)
    }
    pub fn multiview_view_suffix_get(&self, view_index: usize) -> Option<&str> {
        self.render_views.get(view_index).map(|v| v.suffix.as_str())
    }
    pub fn multiview_filepath_get(&self, base_path: &str, view_index: usize) -> String {
        match self.multiview_view_suffix_get(view_index) {
            Some(suffix) if !suffix.is_empty() => format!("{base_path}_{suffix}"),
            _ => base_path.to_string(),
        }
    }
    /// Pixels per metre for the scene unit settings.
    pub fn ppm_get(&self) -> f32 {
        if self.unit_scale_length > 0.0 { 1.0 / self.unit_scale_length } else { 1.0 }
    }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn scene_helpers() {
    let mut scene = SceneRecord::add("Scene");
    scene.frame_set(48.0);
    assert_eq!(scene.ctime_get(), 2.0);
    assert_eq!(scene.frame_snap_by_seconds(1.0, 30.0), 24.0);
    scene.use_preview_range = true;
    scene.preview_start = 10; scene.preview_end = 20;
    scene.frame_clamp_for_playback(true);
    assert_eq!(scene.frame_current, 20.0);
    assert!(scene.get_playback_range().contains(15));
    scene.add_render_view("left", "L");
    scene.add_render_view("right", "R");
    scene.use_multiview = true;
    assert!(scene.multiview_is_stereo3d());
    assert_eq!(scene.multiview_filepath_get("render", 1), "render_R");
    assert_eq!(scene.render_resolution(), (1920, 1080));
} }
