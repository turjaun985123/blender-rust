//! BlenderSession behaviour: session creation/reset, offline render over
//! views, bake pass setup, viewport sync/draw, status/progress reporting
//! and error handling. Own-word mirror over stand-in host/session types;
//! see STATUS for the host seams.
pub const ORIGINAL_PATH: &str = "intern/cycles/blender/session.cpp";
pub const ORIGINAL_LINES: u32 = 1140;
pub const STATUS: &str = "written-partial: RNA/depsgraph access, display-driver drawing, cryptomatte manifest generation, stamp metadata fields, host memory freeing";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeviceTypeMask { #[default] All, Cpu, Cuda, Optix, Hip, Metal, Oneapi }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionParams { pub samples: i32, pub device: String, pub use_tiled: bool,
    pub tile_size: i32, pub threads: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneParams { pub bvh_type: String, pub use_osl: bool, pub shading_system: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BufferParams { pub width: i32, pub height: i32, pub layer: String,
    pub view: String, pub full_width: i32, pub full_height: i32 }

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub fraction: f64, pub status: String, pub substatus: String,
    pub cancel: bool, pub total_time: f64, pub render_time: f64,
    pub update_callbacks: u32, pub cancel_callbacks: u32,
}
impl Progress {
    pub fn reset(&mut self) { *self = Progress::default(); }
    pub fn get_cancel(&self) -> bool { self.cancel }
}
#[derive(Clone, Debug, Default)]
pub struct Session {
    pub params: SessionParams,
    pub progress: Progress,
    pub paused: bool,
    pub error: String,
    pub mem_used: u64, pub mem_peak: u64,
    pub render_calls: u32,
}
impl Session {
    pub fn new(params: SessionParams) -> Self { Self { params, ..Default::default() } }
    pub fn set_pause(&mut self, pause: bool) { self.paused = pause; }
    pub fn reset(&mut self, params: SessionParams, _buffer: &BufferParams) {
        self.params = params;
    }
    pub fn render(&mut self) { self.render_calls += 1; }
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub params: SceneParams,
    pub need_motion: bool,
    pub passes: Vec<String>,
    pub metadata: Vec<(String, String)>,
    pub integrator: Integrator,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Integrator {
    pub use_diffuse: bool, pub use_glossy: bool, pub use_transmission: bool,
    pub use_emission: bool, pub use_direct_light: bool, pub use_indirect_light: bool,
    pub include_albedo: bool,
}
#[derive(Clone, Debug, Default)]
pub struct BlenderSync {
    pub has_updates: bool,
    pub layer_samples: i32,
    pub bound_samples: bool,
    pub synced_views: Vec<String>,
    pub render_passes_synced: bool,
}
impl BlenderSync {
    pub fn tag_update(&mut self) { self.has_updates = true; }
    pub fn get_layer_samples(&self) -> i32 { self.layer_samples }
    pub fn get_layer_bound_samples(&self) -> bool { self.bound_samples }
}
#[derive(Clone, Debug, Default)]
pub struct BlenderDisplayDriver { pub width: i32, pub height: i32, pub draws: u32 }

#[derive(Clone, Debug, Default)]
pub struct HostState {
    pub engine_is_preview: bool,
    pub engine_cancelled: bool,
    pub scene_name: String,
    pub view_layer_name: String,
    pub views: Vec<String>,
    pub resolution_x: i32, pub resolution_y: i32, pub resolution_percentage: i32,
    pub persistent_data: bool,
    pub session_params: SessionParams,
    pub scene_params: SceneParams,
    pub layer_samples: i32,
    pub bound_samples: bool,
}
impl HostState {
    pub fn render_resolution(&self) -> (i32, i32) {
        (self.resolution_x * self.resolution_percentage / 100,
         self.resolution_y * self.resolution_percentage / 100)
    }
}

pub struct BlenderSession {
    pub background: bool,
    pub view_paused: bool,
    pub session: Option<Session>,
    pub scene: Option<Scene>,
    pub sync: Option<BlenderSync>,
    pub last_redraw_time: f64,
    pub b_rlay_name: String,
    pub b_rview_name: String,
    pub last_status: String,
    pub last_error: String,
    pub last_progress: f64,
    pub last_status_time: f64,
    pub width: i32, pub height: i32,
    pub pixelsize: f32,
    pub preview_osl: bool,
    pub start_resize_time: f64,
    pub use_developer_ui: bool,
    pub has_viewport: bool,
    pub draw_last_pass_index: i32,
    pub display_driver: Option<BlenderDisplayDriver>,
    pub full_buffer_files: Vec<String>,
    pub bake_id: i32,
    pub host_memory_freed: bool,
    pub redraw_tags: u32,
    pub update_tags: u32,
}
/// Process-wide settings (command-line driven).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlobalState { pub device_override: DeviceTypeMask,
    pub headless: bool, pub print_render_stats: bool }
impl Default for GlobalState {
    fn default() -> Self { Self { device_override: DeviceTypeMask::All,
        headless: false, print_render_stats: false } }
}
impl BlenderSession {
    pub fn new_offline(preview_osl: bool) -> Self { Self::base(true, preview_osl, false) }
    pub fn new_interactive(width: i32, height: i32) -> Self {
        let mut s = Self::base(false, false, true);
        s.width = width; s.height = height; s
    }
    fn base(background: bool, preview_osl: bool, has_viewport: bool) -> Self {
        Self { background, view_paused: false, session: None, scene: None, sync: None,
            last_redraw_time: 0.0, b_rlay_name: String::new(), b_rview_name: String::new(),
            last_status: String::new(), last_error: String::new(), last_progress: 0.0,
            last_status_time: 0.0, width: 0, height: 0, pixelsize: 1.0, preview_osl,
            start_resize_time: 0.0, use_developer_ui: false, has_viewport,
            draw_last_pass_index: -1, display_driver: None, full_buffer_files: Vec::new(),
            bake_id: 0, host_memory_freed: false, redraw_tags: 0, update_tags: 0 }
    }
    pub fn create_session(&mut self, host: &HostState) {
        self.last_status.clear(); self.last_error.clear(); self.last_progress = 0.0;
        let mut session = Session::new(host.session_params.clone());
        session.set_pause(self.view_paused);
        self.session = Some(session);
        self.scene = Some(Scene { name: host.scene_name.clone(),
            params: host.scene_params.clone(), ..Default::default() });
        self.sync = Some(BlenderSync { has_updates: true,
            layer_samples: host.layer_samples, bound_samples: host.bound_samples,
            ..Default::default() });
        // Viewport and preview renders are not tiled.
        if let Some(s) = &mut self.session {
            if host.engine_is_preview || self.has_viewport { s.params.use_tiled = false; }
            let buffer = BufferParams { width: self.width, height: self.height,
                ..Default::default() };
            let params = s.params.clone();
            s.reset(params, &buffer);
        }
    }
    pub fn free_session(&mut self) {
        self.session = None; self.scene = None; self.sync = None;
        self.display_driver = None;
    }
    /// Pointers can change after undo; a parameter change recreates the
    /// session, a brand-new session keeps its fresh sync object.
    pub fn reset_session(&mut self, host: &HostState) {
        if !self.has_viewport {
            let (w, h) = host.render_resolution();
            self.width = w; self.height = h;
        }
        let is_new_session = self.session.is_none();
        if is_new_session {
            self.create_session(host);
            if self.has_viewport { return; }
        }
        let params_changed = self.scene.as_ref().map_or(true, |s| s.params != host.scene_params)
            || self.session.as_ref().map_or(true, |s| s.params != host.session_params);
        if params_changed && !is_new_session {
            self.free_session();
            self.create_session(host);
        }
        if let Some(s) = &mut self.session {
            s.progress.reset();
            s.mem_peak = s.mem_used;
        }
        if is_new_session {
            self.sync = Some(BlenderSync { has_updates: true,
                layer_samples: host.layer_samples, bound_samples: host.bound_samples,
                ..Default::default() });
        }
    }
    pub fn full_buffer_written(&mut self, filename: &str) {
        self.full_buffer_files.push(filename.to_string());
    }
    pub fn stamp_view_layer_metadata(&mut self, view_layer_name: &str,
                                     stamp: &[(String, String)]) {
        if let Some(scene) = &mut self.scene {
            scene.metadata = stamp.to_vec();
            scene.metadata.push(("ViewLayer".into(), view_layer_name.into()));
        }
    }
    /// Offline render: per view, sync camera+data, free host caches when
    /// allowed, bound the sample count by the layer setting, render.
    pub fn render(&mut self, host: &HostState) {
        if self.session.as_ref().map_or(true, |s| s.progress.get_cancel()) {
            self.update_status_progress();
            if self.session.is_none() { return; }
            if self.session.as_ref().map_or(false, |s| s.progress.get_cancel()) { return; }
        }
        self.ensure_display_driver_if_needed();
        if self.b_rlay_name != host.view_layer_name {
            self.b_rlay_name = host.view_layer_name.clone();
            self.draw_last_pass_index = -1;
        }
        if let Some(sync) = &mut self.sync { sync.render_passes_synced = true; }
        let views = if host.views.is_empty() { vec![String::new()] } else { host.views.clone() };
        for (view_index, view) in views.iter().enumerate() {
            self.b_rview_name = view.clone();
            let need_motion = self.scene.as_ref().map_or(false, |s| s.need_motion);
            if need_motion && view_index > 0 {
                if let Some(sync) = &mut self.sync { sync.tag_update(); }
            }
            if let Some(sync) = &mut self.sync {
                sync.synced_views.push(view.clone());
                sync.has_updates = false;
            }
            let can_free_cache = view_index + 1 == views.len();
            if can_free_cache { self.free_blender_memory_if_possible(); }
            // Different noise pattern per view.
            let samples = self.sync.as_ref().map_or(0, |s| s.get_layer_samples());
            let bound = self.sync.as_ref().map_or(false, |s| s.get_layer_bound_samples());
            if let Some(session) = &mut self.session {
                if samples != 0 && (!bound || samples < session.params.samples) {
                    session.params.samples = samples;
                }
                session.render();
            }
            if self.session.as_ref().map_or(false, |s| s.progress.get_cancel()) { break; }
        }
        let name = self.b_rlay_name.clone();
        self.stamp_view_layer_metadata(&name, &[]);
        self.update_status_progress();
    }
    pub fn render_frame_finish(&mut self, host: &HostState) {
        if !host.persistent_data {
            // Dereference scene-graph nodes before the scene goes away.
            self.sync = None;
        }
        let files = std::mem::take(&mut self.full_buffer_files);
        for _file in &files {
            if self.check_and_report_session_error() { break; }
        }
        self.display_driver = None;
    }
    pub fn bake(&mut self, host: &HostState, bake_type: &str, bake_filter: i32,
                bake_width: i32, bake_height: i32) -> bool {
        self.reset_session(host);
        self.bake_id += 1;
        let setup = match &mut self.scene {
            Some(scene) => bake_setup_pass(scene, bake_type, bake_filter),
            None => false,
        };
        if !setup { return false; }
        self.width = bake_width; self.height = bake_height;
        self.ensure_display_driver_if_needed();
        if let Some(session) = &mut self.session { session.render(); }
        self.update_bake_progress();
        true
    }
    pub fn synchronize(&mut self, host: &HostState) {
        self.reset_session(host);
        if let Some(sync) = &mut self.sync {
            if sync.has_updates {
                sync.synced_views.push(self.b_rview_name.clone());
                sync.has_updates = false;
            }
        }
        self.update_status_progress();
    }
    pub fn draw(&mut self, _width: i32, _height: i32) {
        self.ensure_display_driver_if_needed();
        if let Some(d) = &mut self.display_driver { d.draws += 1; }
        self.draw_last_pass_index = 0;
    }
    pub fn view_pause(&mut self, pause: bool) {
        self.view_paused = pause;
        if let Some(s) = &mut self.session { s.set_pause(pause); }
    }
    pub fn view_draw(&mut self, width: i32, height: i32) {
        if width != self.width || height != self.height {
            self.width = width; self.height = height;
            self.start_resize_time = self.last_redraw_time;
            if let Some(sync) = &mut self.sync { sync.tag_update(); }
        }
        self.draw(width, height);
    }
    pub fn get_status(&self) -> (String, String) {
        match &self.session {
            Some(s) => (s.progress.status.clone(), s.progress.substatus.clone()),
            None => (self.last_status.clone(), String::new()),
        }
    }
    pub fn get_progress(&self) -> (f64, f64, f64) {
        match &self.session {
            Some(s) => (s.progress.fraction, s.progress.total_time, s.progress.render_time),
            None => (self.last_progress, 0.0, 0.0),
        }
    }
    pub fn update_bake_progress(&mut self) { self.update_status_progress(); }
    pub fn update_status_progress(&mut self) {
        let (status, _) = self.get_status();
        let (fraction, _, _) = self.get_progress();
        if status != self.last_status || (fraction - self.last_progress).abs() > f64::EPSILON {
            self.last_status = status;
            self.last_progress = fraction;
            self.tag_redraw();
        }
    }
    /// True when a session error was reported to the engine.
    pub fn check_and_report_session_error(&mut self) -> bool {
        let error = self.session.as_ref().map(|s| s.error.clone()).unwrap_or_default();
        if error.is_empty() { return false; }
        self.last_error = error;
        self.last_status = "Error".into();
        true
    }
    pub fn tag_update(&mut self) {
        self.update_tags += 1;
        if let Some(sync) = &mut self.sync { sync.tag_update(); }
    }
    pub fn tag_redraw(&mut self) { self.redraw_tags += 1; }
    pub fn test_cancel(&mut self, engine_cancelled: bool) {
        if engine_cancelled {
            if let Some(s) = &mut self.session { s.progress.cancel = true; }
        }
    }
    pub fn free_blender_memory_if_possible(&mut self) {
        // Only in background/headless-style runs is host data disposable.
        if self.background { self.host_memory_freed = true; }
    }
    pub fn ensure_display_driver_if_needed(&mut self) {
        if self.display_driver.is_none() {
            self.display_driver = Some(BlenderDisplayDriver {
                width: self.width, height: self.height, draws: 0 });
        }
    }
}
/// Cryptomatte layer entry for a render result (name + manifest).
pub fn add_cryptomatte_layer(layers: &mut Vec<(String, String)>, name: &str,
                             manifest: &str) {
    layers.retain(|(n, _)| n != name);
    layers.push((name.to_string(), manifest.to_string()));
}
pub const BAKE_FILTER_DIRECT: i32 = 1;
pub const BAKE_FILTER_INDIRECT: i32 = 2;
pub const BAKE_FILTER_COLOR: i32 = 4;
pub const BAKE_FILTER_DIFFUSE: i32 = 8;
pub const BAKE_FILTER_GLOSSY: i32 = 16;
pub const BAKE_FILTER_TRANSM: i32 = 32;
pub const BAKE_FILTER_EMIT: i32 = 64;
/// Configure integrator + pass for a bake type; false for unknown types.
pub fn bake_setup_pass(scene: &mut Scene, bake_type: &str, bake_filter: i32) -> bool {
    let direct = bake_filter & BAKE_FILTER_DIRECT != 0;
    let indirect = bake_filter & BAKE_FILTER_INDIRECT != 0;
    let color = bake_filter & BAKE_FILTER_COLOR != 0;
    let it = &mut scene.integrator;
    *it = Integrator::default();
    let pass: &str = match bake_type {
        "POSITION" => "position", "NORMAL" => "normal", "UV" => "uv",
        "ROUGHNESS" => "roughness", "EMIT" => "emission",
        "ENVIRONMENT" => "environment", "AO" => "ao",
        "SHADOW" => { it.use_diffuse = true; "combined" }
        "COMBINED" => {
            it.use_direct_light = direct;
            it.use_indirect_light = indirect;
            it.include_albedo = color;
            it.use_diffuse = bake_filter & BAKE_FILTER_DIFFUSE != 0;
            it.use_glossy = bake_filter & BAKE_FILTER_GLOSSY != 0;
            it.use_transmission = bake_filter & BAKE_FILTER_TRANSM != 0;
            it.use_emission = bake_filter & BAKE_FILTER_EMIT != 0;
            "combined"
        }
        "DIFFUSE" | "GLOSSY" | "TRANSMISSION" => {
            it.use_direct_light = direct;
            it.use_indirect_light = indirect;
            it.include_albedo = color;
            it.use_diffuse = bake_type == "DIFFUSE";
            it.use_glossy = bake_type == "GLOSSY";
            it.use_transmission = bake_type == "TRANSMISSION";
            match (bake_type, direct, indirect) {
                ("DIFFUSE", true, true) => "diffuse_combined",
                ("DIFFUSE", true, false) => "diffuse_direct",
                ("DIFFUSE", false, true) => "diffuse_indirect",
                ("GLOSSY", true, true) => "glossy_combined",
                ("GLOSSY", true, false) => "glossy_direct",
                ("GLOSSY", false, true) => "glossy_indirect",
                ("TRANSMISSION", true, true) => "transmission_combined",
                ("TRANSMISSION", true, false) => "transmission_direct",
                ("TRANSMISSION", false, true) => "transmission_indirect",
                _ => "combined",
            }
        }
        _ => return false,
    };
    scene.passes = vec![pass.to_string()];
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    fn host() -> HostState {
        HostState { scene_name: "Scene".into(), view_layer_name: "ViewLayer".into(),
            views: vec!["left".into(), "right".into()],
            resolution_x: 100, resolution_y: 50, resolution_percentage: 100,
            session_params: SessionParams { samples: 128, use_tiled: true, ..Default::default() },
            layer_samples: 64, bound_samples: true, ..Default::default() }
    }
    #[test] fn render_views_bounds_samples_and_frees() {
        let mut s = BlenderSession::new_offline(false);
        let h = host();
        s.reset_session(&h);
        assert_eq!((s.width, s.height), (100, 50));
        s.render(&h);
        let session = s.session.as_ref().unwrap();
        assert_eq!(session.render_calls, 2);
        assert_eq!(session.params.samples, 64);
        assert!(s.host_memory_freed);
        s.full_buffer_written("out.exr");
        s.render_frame_finish(&h);
        assert!(s.sync.is_none() && s.full_buffer_files.is_empty());
    }
    #[test] fn bake_pass_setup() {
        let mut scene = Scene::default();
        assert!(bake_setup_pass(&mut scene, "DIFFUSE",
            BAKE_FILTER_DIRECT | BAKE_FILTER_COLOR));
        assert_eq!(scene.passes, vec!["diffuse_direct".to_string()]);
        assert!(scene.integrator.use_diffuse && scene.integrator.include_albedo);
        assert!(!bake_setup_pass(&mut scene, "NOPE", 0));
    }
    #[test] fn cancel_and_error_reporting() {
        let mut s = BlenderSession::new_offline(false);
        s.reset_session(&host());
        s.test_cancel(true);
        assert!(s.session.as_ref().unwrap().progress.cancel);
        s.session.as_mut().unwrap().error = "device lost".into();
        assert!(s.check_and_report_session_error());
        assert_eq!(s.last_error, "device lost");
    }
}
