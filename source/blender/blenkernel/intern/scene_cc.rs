//! Scene data: creation defaults, frame/time handling, markers and
//! camera switching, render settings, multiview, orientation slots and
//! depsgraph storage keyed by view layer.
//!
//! Subsystems that live elsewhere (depsgraph evaluation, sequencer,
//! compositor, color management, blend IO) are represented by the data
//! this file owns and by explicit reference lists for ID walking, so the
//! logic that is local to scenes is implemented for real.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/scene.cc";
pub const ORIGINAL_LINES: usize = 3927;
pub const STATUS: &str = "written-partial: depsgraph evaluation, sequencer/compositor/tool-settings internals, color management, RNA/DNA runtime and blend-file read/write omitted; ID walking reduced to collected references";

// Verified against DNA_scene_types.h / DNA_scene_enums.h / DNA_view3d_types.h.
pub const MAXFRAME: i32 = 1_048_574;
pub const SCER_PRV_RANGE: i32 = 1 << 0;
pub const SCER_ALLOW_PREROLL: i32 = 1 << 2;
pub const R_BORDER: i32 = 1 << 9;
pub const R_CROP: i32 = 1 << 11;
pub const R_NO_CAMERA_SWITCH: i32 = 1 << 12;
pub const R_FIXED_THREADS: i32 = 1 << 19;
pub const R_MULTIVIEW: i32 = 1 << 21;
pub const R_SIMPLIFY: i32 = 1 << 24;
pub const SCE_VIEW_DISABLE: i32 = 1 << 0;
pub const SCE_VIEWS_FORMAT_STEREO_3D: i32 = 0;
pub const SCE_VIEWS_FORMAT_MULTIVIEW: i32 = 1;
pub const STEREO_LEFT_NAME: &str = "left";
pub const STEREO_RIGHT_NAME: &str = "right";
pub const STEREO_LEFT_SUFFIX: &str = "_L";
pub const STEREO_RIGHT_SUFFIX: &str = "_R";
pub const SCE_ORIENT_DEFAULT: usize = 0;
pub const SCE_ORIENT_TRANSLATE: usize = 1;
pub const SCE_ORIENT_ROTATE: usize = 2;
pub const SCE_ORIENT_SCALE: usize = 3;
pub const NUM_ORIENTATION_SLOTS: usize = 4;
pub const SELECT: i32 = 1;
pub const V3D_ORIENT_CUSTOM: i32 = 1024;
pub const V3D_GIZMO_SHOW_OBJECT_TRANSLATE: i32 = 1 << 0;
pub const V3D_GIZMO_SHOW_OBJECT_ROTATE: i32 = 1 << 1;
pub const V3D_GIZMO_SHOW_OBJECT_SCALE: i32 = 1 << 2;
pub const ENGINE_EEVEE: &str = "BLENDER_EEVEE";
pub const ENGINE_EEVEE_NEXT: &str = "BLENDER_EEVEE_NEXT";
pub const ENGINE_WORKBENCH: &str = "BLENDER_WORKBENCH";
pub const ENGINE_CYCLES: &str = "CYCLES";
/// Object visibility bit: hidden from renders.
pub const OB_HIDE_RENDER: i32 = 1 << 2;

/// Cycles feature set; must match the Cycles add-on enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CyclesFeatureSet {
    Supported = 0,
    Experimental = 1,
}

/// A one-channel curve mapping with a preset shape, as used for paint
/// falloff and cavity curves. Points are `(x, y)` in unit space.
#[derive(Debug, Clone, PartialEq)]
pub struct CurveMapping {
    pub points: Vec<(f32, f32)>,
    pub preset: CurvePreset,
    pub extend_extrapolate: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurvePreset {
    Line,
    LineInverted,
    Max,
    Gauss,
    Bell,
}

impl CurveMapping {
    pub fn from_preset(preset: CurvePreset) -> Self {
        let points = match preset {
            CurvePreset::Line => vec![(0.0, 0.0), (1.0, 1.0)],
            CurvePreset::LineInverted => vec![(0.0, 1.0), (1.0, 0.0)],
            CurvePreset::Max => vec![(0.0, 1.0), (1.0, 1.0)],
            CurvePreset::Gauss => (0..=8)
                .map(|i| {
                    let x = i as f32 / 8.0;
                    let d = (x - 0.5) * 3.0;
                    (x, (-d * d).exp())
                })
                .collect(),
            CurvePreset::Bell => (0..=8)
                .map(|i| {
                    let x = i as f32 / 8.0;
                    (x, (std::f32::consts::PI * x).sin())
                })
                .collect(),
        };
        Self {
            points,
            preset,
            extend_extrapolate: true,
        }
    }

    /// Evaluate with linear interpolation between points; outside the
    /// range the end values hold unless extrapolation is enabled.
    pub fn evaluate(&self, x: f32) -> f32 {
        if self.points.is_empty() {
            return 0.0;
        }
        let first = self.points[0];
        let last = self.points[self.points.len() - 1];
        if x <= first.0 {
            if self.extend_extrapolate && self.points.len() > 1 {
                let next = self.points[1];
                let slope = (next.1 - first.1) / (next.0 - first.0).max(f32::EPSILON);
                return first.1 + slope * (x - first.0);
            }
            return first.1;
        }
        if x >= last.0 {
            if self.extend_extrapolate && self.points.len() > 1 {
                let prev = self.points[self.points.len() - 2];
                let slope = (last.1 - prev.1) / (last.0 - prev.0).max(f32::EPSILON);
                return last.1 + slope * (x - last.0);
            }
            return last.1;
        }
        for pair in self.points.windows(2) {
            let (x0, y0) = pair[0];
            let (x1, y1) = pair[1];
            if x >= x0 && x <= x1 {
                let t = (x - x0) / (x1 - x0).max(f32::EPSILON);
                return y0 + t * (y1 - y0);
            }
        }
        last.1
    }
}

/// Default sculpt cavity curve: a line without extrapolation.
pub fn sculpt_default_cavity_curve() -> CurveMapping {
    let mut curve = CurveMapping::from_preset(CurvePreset::Line);
    curve.extend_extrapolate = false;
    curve
}

pub fn paint_default_curve() -> CurveMapping {
    CurveMapping::from_preset(CurvePreset::Line)
}

pub fn paint_default_curve_inverted() -> CurveMapping {
    CurveMapping::from_preset(CurvePreset::LineInverted)
}

/// One render view (stereo left/right or a multiview camera).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneRenderView {
    pub name: String,
    pub suffix: String,
    pub viewflag: i32,
}

impl SceneRenderView {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            suffix: String::new(),
            viewflag: 0,
        }
    }
}

/// Border rectangle in normalized image coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Border {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

impl Default for Border {
    fn default() -> Self {
        Self {
            xmin: 0.0,
            xmax: 1.0,
            ymin: 0.0,
            ymax: 1.0,
        }
    }
}

/// Render settings owned by the scene.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderData {
    pub engine: String,
    pub pic: String,
    pub bake_filepath: String,
    pub cfra: i32,
    pub subframe: f32,
    pub sfra: i32,
    pub efra: i32,
    pub psfra: i32,
    pub pefra: i32,
    pub flag: i32,
    pub mode: i32,
    pub scemode: i32,
    pub framelen: f32,
    pub frs_sec: i32,
    pub frs_sec_base: f32,
    pub xsch: i32,
    pub ysch: i32,
    pub size: i32,
    pub xasp: f32,
    pub yasp: f32,
    pub border: Border,
    pub threads: i32,
    pub preview_pixel_size: i32,
    pub simplify_subsurf: i32,
    pub simplify_subsurf_render: i32,
    pub simplify_particles: f32,
    pub simplify_particles_render: f32,
    pub views: Vec<SceneRenderView>,
    pub views_format: i32,
    pub actview: i32,
    pub ppm_base: f32,
    pub ppm_factor: f32,
    pub mblur_shutter_curve: CurveMapping,
}

impl Default for RenderData {
    fn default() -> Self {
        Self {
            engine: ENGINE_EEVEE.to_string(),
            pic: String::new(),
            bake_filepath: String::new(),
            cfra: 1,
            subframe: 0.0,
            sfra: 1,
            efra: 250,
            psfra: 1,
            pefra: 250,
            flag: 0,
            mode: 0,
            scemode: 0,
            framelen: 1.0,
            frs_sec: 24,
            frs_sec_base: 1.0,
            xsch: 1920,
            ysch: 1080,
            size: 100,
            xasp: 1.0,
            yasp: 1.0,
            border: Border::default(),
            threads: 0,
            preview_pixel_size: 0,
            simplify_subsurf: 0,
            simplify_subsurf_render: 0,
            simplify_particles: 1.0,
            simplify_particles_render: 1.0,
            views: Vec::new(),
            views_format: SCE_VIEWS_FORMAT_STEREO_3D,
            actview: 0,
            ppm_base: 0.0,
            ppm_factor: 1.0,
            mblur_shutter_curve: CurveMapping::from_preset(CurvePreset::Max),
        }
    }
}

/// A timeline marker, optionally bound to a camera for camera switching.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeMarker {
    pub name: String,
    pub frame: i32,
    pub camera: Option<u64>,
    pub camera_visibility_flag: i32,
}

/// Transform orientation slot (default / translate / rotate / scale).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransformOrientationSlot {
    pub flag: i32,
    pub type_: i32,
    pub index_custom: i32,
}

impl Default for TransformOrientationSlot {
    fn default() -> Self {
        Self {
            flag: 0,
            type_: 0,
            index_custom: -1,
        }
    }
}

/// A named custom transform orientation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformOrientation {
    pub name: String,
    pub index: i32,
}

/// View layer reduced to identity plus the objects it contains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewLayer {
    pub name: String,
    pub object_ids: Vec<u64>,
}

/// Unit settings; creation defaults to metric with unit scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitSettings {
    pub system_metric: bool,
    pub scale_length: f32,
}

impl Default for UnitSettings {
    fn default() -> Self {
        Self {
            system_metric: true,
            scale_length: 1.0,
        }
    }
}

/// Tool settings slice created with a scene: paint randomness curves and
/// grease-pencil falloff curves.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolSettings {
    pub autokey_mode: i32,
    pub curve_rand_hue: CurveMapping,
    pub curve_rand_saturation: CurveMapping,
    pub curve_rand_value: CurveMapping,
    pub gp_sculpt_falloff: CurveMapping,
    pub gp_sculpt_primitive: CurveMapping,
}

impl Default for ToolSettings {
    fn default() -> Self {
        Self {
            autokey_mode: 0,
            curve_rand_hue: paint_default_curve(),
            curve_rand_saturation: paint_default_curve(),
            curve_rand_value: paint_default_curve(),
            gp_sculpt_falloff: CurveMapping::from_preset(CurvePreset::Gauss),
            gp_sculpt_primitive: CurveMapping::from_preset(CurvePreset::Bell),
        }
    }
}

/// Playback frame range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScenePlaybackRange {
    pub start_frame: i32,
    pub end_frame: i32,
}

/// The scene itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub name: String,
    pub is_linked: bool,
    pub r: RenderData,
    pub unit: UnitSettings,
    pub camera: Option<u64>,
    pub markers: Vec<TimeMarker>,
    pub view_layers: Vec<ViewLayer>,
    pub master_collection_objects: Vec<u64>,
    pub orientation_slots: [TransformOrientationSlot; NUM_ORIENTATION_SLOTS],
    pub transform_orientations: Vec<TransformOrientation>,
    pub toolsettings: ToolSettings,
    /// Background ("set") scene id, forming a chain.
    pub set: Option<u64>,
    pub rigidbody_world_present: bool,
    pub rigidbody_group_present: bool,
    pub rigidbody_muted: bool,
    pub display_device: String,
    pub view_transform: String,
    /// Depsgraphs keyed by view-layer name.
    pub depsgraphs: HashMap<String, u64>,
}

impl Scene {
    /// Create a scene with upstream creation defaults: Eevee engine,
    /// stereo left/right render views, metric units, one view layer and
    /// fresh tool settings.
    pub fn new(name: &str, render_dir: &str, autokey_mode: i32) -> Self {
        let mut scene = Self {
            name: name.to_string(),
            is_linked: false,
            r: RenderData::default(),
            unit: UnitSettings::default(),
            camera: None,
            markers: Vec::new(),
            view_layers: Vec::new(),
            master_collection_objects: Vec::new(),
            orientation_slots: [TransformOrientationSlot::default(); NUM_ORIENTATION_SLOTS],
            transform_orientations: Vec::new(),
            toolsettings: ToolSettings {
                autokey_mode,
                ..ToolSettings::default()
            },
            set: None,
            rigidbody_world_present: false,
            rigidbody_group_present: false,
            rigidbody_muted: false,
            display_device: String::new(),
            view_transform: "AgX".to_string(),
            depsgraphs: HashMap::new(),
        };
        scene.r.pic = render_dir.to_string();
        scene.r.bake_filepath = render_dir.to_string();
        scene.add_render_view(Some(STEREO_LEFT_NAME));
        if let Some(view) = scene.r.views.first_mut() {
            view.suffix = STEREO_LEFT_SUFFIX.to_string();
        }
        scene.add_render_view(Some(STEREO_RIGHT_NAME));
        if let Some(view) = scene.r.views.last_mut() {
            view.suffix = STEREO_RIGHT_SUFFIX.to_string();
        }
        scene.view_layers.push(ViewLayer {
            name: "ViewLayer".to_string(),
            object_ids: Vec::new(),
        });
        scene
    }

    /// Deep copy of scene-owned data. Runtime state (depsgraphs) is not
    /// carried over, matching upstream copy behaviour.
    pub fn copy_data(&self) -> Scene {
        let mut copy = self.clone();
        copy.depsgraphs.clear();
        copy
    }

    pub fn frames_per_second(&self) -> f64 {
        f64::from(self.r.frs_sec) / f64::from(self.r.frs_sec_base)
    }

    pub fn playback_start(&self) -> i32 {
        if self.r.flag & SCER_PRV_RANGE != 0 {
            self.r.psfra
        } else {
            self.r.sfra
        }
    }

    pub fn playback_end(&self) -> i32 {
        if self.r.flag & SCER_PRV_RANGE != 0 {
            self.r.pefra
        } else {
            self.r.efra
        }
    }

    pub fn playback_range(&self) -> ScenePlaybackRange {
        ScenePlaybackRange {
            start_frame: self.playback_start(),
            end_frame: self.playback_end(),
        }
    }

    /// Current frame including subframe, scaled by frame length.
    pub fn ctime_get(&self) -> f32 {
        self.frame_to_ctime(self.r.cfra)
    }

    pub fn frame_to_ctime(&self, frame: i32) -> f32 {
        (frame as f32 + self.r.subframe) * self.r.framelen
    }

    pub fn frame_get(&self) -> f32 {
        self.r.cfra as f32 + self.r.subframe
    }

    pub fn frame_set(&mut self, frame: f32) {
        let intpart = frame.trunc();
        self.r.subframe = frame - intpart;
        self.r.cfra = intpart as i32;
    }

    /// Wrap/clamp the current frame into the playback range. Crossing
    /// the end while playing resets to the opposite end to avoid a
    /// one-frame flicker; preroll disables the hard clamp.
    pub fn frame_clamp_for_playback(&mut self, is_playing_forward: bool) {
        let range = self.playback_range();
        if is_playing_forward {
            if self.r.cfra > range.end_frame {
                self.r.cfra = range.start_frame;
            }
        } else if self.r.cfra < range.start_frame {
            self.r.cfra = range.end_frame;
        }
        if self.r.flag & SCER_ALLOW_PREROLL == 0 {
            self.r.cfra = self.r.cfra.clamp(range.start_frame, range.end_frame);
        }
    }

    /// Snap a frame to the nearest multiple of an interval in seconds.
    pub fn frame_snap_by_seconds(&self, interval_in_seconds: f64, frame: f32) -> f32 {
        debug_assert!(interval_in_seconds > 0.0);
        debug_assert!(self.frames_per_second() > 0.0);
        let interval_frames = self.frames_per_second() * interval_in_seconds;
        let prev = interval_frames * (f64::from(frame) / interval_frames).floor();
        let next = prev + interval_frames.ceil();
        let frame = f64::from(frame);
        if frame - prev < next - frame {
            prev as f32
        } else {
            next as f32
        }
    }

    /// Camera bound to the latest marker at or before `time`; when no
    /// such marker exists, the earliest marker camera wins. Markers
    /// whose camera is hidden from render are ignored, and the whole
    /// mechanism can be disabled in render settings.
    pub fn camera_switch_find(&self, time: i32) -> Option<u64> {
        if self.r.mode & R_NO_CAMERA_SWITCH != 0 {
            return None;
        }
        let mut frame = -(MAXFRAME + 1);
        let mut min_frame = MAXFRAME + 1;
        let mut camera = None;
        let mut first_camera = None;
        for marker in &self.markers {
            if let Some(marker_camera) = marker.camera {
                if marker.camera_visibility_flag & OB_HIDE_RENDER != 0 {
                    continue;
                }
                if marker.frame <= time && marker.frame > frame {
                    camera = Some(marker_camera);
                    frame = marker.frame;
                    if frame == time {
                        break;
                    }
                }
                if marker.frame < min_frame {
                    first_camera = Some(marker_camera);
                    min_frame = marker.frame;
                }
            }
        }
        camera.or(first_camera)
    }

    /// Apply camera switching for the current frame; returns whether the
    /// scene camera changed.
    pub fn camera_switch_update(&mut self) -> bool {
        let camera = self.camera_switch_find(self.ctime_get() as i32);
        if camera.is_some() && camera != self.camera {
            self.camera = camera;
            return true;
        }
        false
    }

    pub fn find_marker_name(&self, frame: i32) -> Option<&str> {
        self.markers
            .iter()
            .find(|marker| marker.frame == frame)
            .map(|marker| marker.name.as_str())
    }

    /// Name of the marker at `frame`, else the closest marker before it.
    pub fn find_last_marker_name(&self, frame: i32) -> Option<&str> {
        let mut best: Option<&TimeMarker> = None;
        let mut best_frame = -MAXFRAME * 2;
        for marker in &self.markers {
            if marker.frame == frame {
                return Some(marker.name.as_str());
            }
            if marker.frame > best_frame && marker.frame < frame {
                best = Some(marker);
                best_frame = marker.frame;
            }
        }
        best.map(|marker| marker.name.as_str())
    }

    pub fn has_view_layer(&self, name: &str) -> bool {
        self.view_layers.iter().any(|layer| layer.name == name)
    }

    pub fn object_find(&self, object_id: u64) -> bool {
        self.view_layers
            .iter()
            .any(|layer| layer.object_ids.contains(&object_id))
    }

    /// Orientation slot for an index, falling back to the default slot
    /// when the requested slot is not selected.
    pub fn orientation_slot_get(&self, slot_index: usize) -> &TransformOrientationSlot {
        let index = if self.orientation_slots[slot_index].flag & SELECT == 0 {
            SCE_ORIENT_DEFAULT
        } else {
            slot_index
        };
        &self.orientation_slots[index]
    }

    pub fn orientation_slot_get_from_flag(&self, flag: i32) -> &TransformOrientationSlot {
        let slot_index = if flag & V3D_GIZMO_SHOW_OBJECT_TRANSLATE != 0 {
            SCE_ORIENT_TRANSLATE
        } else if flag & V3D_GIZMO_SHOW_OBJECT_ROTATE != 0 {
            SCE_ORIENT_ROTATE
        } else if flag & V3D_GIZMO_SHOW_OBJECT_SCALE != 0 {
            SCE_ORIENT_SCALE
        } else {
            SCE_ORIENT_DEFAULT
        };
        self.orientation_slot_get(slot_index)
    }

    pub fn transform_orientation_find(&self, index: i32) -> Option<&TransformOrientation> {
        self.transform_orientations
            .iter()
            .find(|orientation| orientation.index == index)
    }

    pub fn transform_orientation_remove(&mut self, index: i32) {
        self.transform_orientations
            .retain(|orientation| orientation.index != index);
    }

    pub fn uses_eevee(&self) -> bool {
        self.r.engine == ENGINE_EEVEE
    }

    pub fn uses_workbench(&self) -> bool {
        self.r.engine == ENGINE_WORKBENCH
    }

    pub fn uses_cycles(&self) -> bool {
        self.r.engine == ENGINE_CYCLES
    }

    pub fn uses_shader_previews(&self) -> bool {
        self.uses_eevee() || self.uses_cycles()
    }

    pub fn check_rigidbody_active(&self) -> bool {
        self.rigidbody_world_present && self.rigidbody_group_present && !self.rigidbody_muted
    }

    /// Add a render view, uniquifying its name with `.001` suffixes.
    pub fn add_render_view(&mut self, name: Option<&str>) -> usize {
        let base = name.unwrap_or("RenderView");
        let taken = |candidate: &str, views: &[SceneRenderView]| {
            views.iter().any(|view| view.name == candidate)
        };
        let mut unique = base.to_string();
        if taken(&unique, &self.r.views) {
            for n in 1..1000 {
                let candidate = format!("{base}.{n:03}");
                if !taken(&candidate, &self.r.views) {
                    unique = candidate;
                    break;
                }
            }
        }
        self.r.views.push(SceneRenderView::new(&unique));
        self.r.views.len() - 1
    }

    /// Remove a render view by index; the last remaining view is kept.
    pub fn remove_render_view(&mut self, index: usize) -> bool {
        if index >= self.r.views.len() || self.r.views.len() <= 1 {
            return false;
        }
        self.r.views.remove(index);
        self.r.actview = 0;
        true
    }

    /// ID references owned by the scene, for library walking: camera,
    /// marker cameras and background scene.
    pub fn foreach_id_references(&self) -> Vec<u64> {
        let mut refs = Vec::new();
        if let Some(camera) = self.camera {
            refs.push(camera);
        }
        for marker in &self.markers {
            if let Some(camera) = marker.camera {
                refs.push(camera);
            }
        }
        if let Some(set) = self.set {
            refs.push(set);
        }
        refs
    }

    // -- Depsgraph storage ------------------------------------------------

    pub fn ensure_depsgraph(&mut self, view_layer: &str, create: impl FnOnce() -> u64) -> u64 {
        *self.depsgraphs.entry(view_layer.to_string()).or_insert_with(create)
    }

    pub fn get_depsgraph(&self, view_layer: &str) -> Option<u64> {
        self.depsgraphs.get(view_layer).copied()
    }

    pub fn free_view_layer_depsgraph(&mut self, view_layer: &str) {
        self.depsgraphs.remove(view_layer);
    }

    pub fn free_depsgraph_hash(&mut self) {
        self.depsgraphs.clear();
    }
}

/// Set an orientation slot from a combined orientation index: values at
/// or above `V3D_ORIENT_CUSTOM` address custom orientations.
pub fn orientation_slot_set_index(slot: &mut TransformOrientationSlot, orientation: i32) {
    if orientation >= V3D_ORIENT_CUSTOM {
        slot.type_ = V3D_ORIENT_CUSTOM;
        slot.index_custom = orientation - V3D_ORIENT_CUSTOM;
    } else {
        slot.type_ = orientation;
        slot.index_custom = -1;
    }
}

pub fn orientation_slot_get_index(slot: &TransformOrientationSlot) -> i32 {
    if slot.type_ == V3D_ORIENT_CUSTOM {
        V3D_ORIENT_CUSTOM + slot.index_custom
    } else {
        slot.type_
    }
}

/// Whether a scene may be removed from a file: linked scenes always,
/// local scenes only when another local scene remains. Local scenes are
/// expected before linked ones in the list, as upstream.
pub fn scene_can_be_removed(scenes: &[Scene], index: usize) -> bool {
    if scenes[index].is_linked {
        return true;
    }
    for (i, other) in scenes.iter().enumerate() {
        if other.is_linked {
            break;
        }
        if i != index {
            return true;
        }
    }
    false
}

/// Closest neighbour scene (previous first, then next) accepted by the
/// optional validation predicate.
pub fn scene_find_replacement<F: Fn(&Scene) -> bool>(
    scenes: &[Scene],
    index: usize,
    validate: Option<F>,
) -> Option<usize> {
    let accepted = |scene: &Scene| validate.as_ref().is_none_or(|cb| cb(scene));
    for i in (0..index).rev() {
        if accepted(&scenes[i]) {
            return Some(i);
        }
    }
    for i in (index + 1)..scenes.len() {
        if accepted(&scenes[i]) {
            return Some(i);
        }
    }
    None
}

/// Validate a background-scene chain for cycles. `resolve` maps a scene
/// id to its own background id. On a cycle the start scene's link must
/// be cleared by the caller; this returns false.
pub fn scene_validate_setscene<F: Fn(u64) -> Option<u64>>(
    start_set: Option<u64>,
    total_scenes: usize,
    resolve: F,
) -> bool {
    let mut current = start_set;
    let mut steps = 0usize;
    while let Some(id) = current {
        steps += 1;
        if steps > total_scenes {
            return false;
        }
        current = resolve(id);
    }
    true
}

/// Render simplification: subdivision level cap.
pub fn get_render_subsurf_level(r: &RenderData, level: i32, for_render: bool) -> i32 {
    if r.mode & R_SIMPLIFY != 0 {
        if for_render {
            return r.simplify_subsurf_render.min(level);
        }
        return r.simplify_subsurf.min(level);
    }
    level
}

/// Render simplification: child particle count scaling (truncating).
pub fn get_render_child_particle_number(r: &RenderData, child_num: i32, for_render: bool) -> i32 {
    if r.mode & R_SIMPLIFY != 0 {
        let factor = if for_render {
            r.simplify_particles_render
        } else {
            r.simplify_particles
        };
        return (factor * child_num as f32) as i32;
    }
    child_num
}

/// Thread count: command-line override wins, then a fixed scene value,
/// then the system count; always at least one.
pub fn render_num_threads(r: &RenderData, override_threads: i32, system_threads: i32) -> i32 {
    if override_threads > 0 {
        return override_threads;
    }
    let threads = if r.mode & R_FIXED_THREADS != 0 {
        r.threads
    } else {
        system_threads
    };
    threads.max(1)
}

/// Output resolution after percentage scaling and optional border crop.
/// Crop uses integer bounds differences to match the render pipeline.
pub fn render_resolution(r: &RenderData, use_crop: bool) -> (i32, i32) {
    let mut width = (r.xsch * r.size) / 100;
    let mut height = (r.ysch * r.size) / 100;
    if use_crop && r.mode & R_BORDER != 0 && r.mode & R_CROP != 0 {
        width = (r.border.xmax * width as f32) as i32 - (r.border.xmin * width as f32) as i32;
        height = (r.border.ymax * height as f32) as i32 - (r.border.ymin * height as f32) as i32;
    }
    (width, height)
}

pub fn render_preview_pixel_size(r: &RenderData, user_pixel_size: f32) -> i32 {
    if r.preview_pixel_size == 0 {
        if user_pixel_size > 1.5 {
            2
        } else {
            1
        }
    } else {
        r.preview_pixel_size
    }
}

// -- Multiview ------------------------------------------------------------

fn find_view<'a>(r: &'a RenderData, name: &str) -> Option<&'a SceneRenderView> {
    r.views.iter().find(|view| view.name == name)
}

pub fn multiview_num_views(r: &RenderData) -> usize {
    if r.scemode & R_MULTIVIEW == 0 {
        return 1;
    }
    if r.views_format == SCE_VIEWS_FORMAT_STEREO_3D {
        let mut total = 0;
        for name in [STEREO_LEFT_NAME, STEREO_RIGHT_NAME] {
            if let Some(view) = find_view(r, name) {
                if view.viewflag & SCE_VIEW_DISABLE == 0 {
                    total += 1;
                }
            }
        }
        total
    } else {
        r.views
            .iter()
            .filter(|view| view.viewflag & SCE_VIEW_DISABLE == 0)
            .count()
    }
}

pub fn multiview_is_stereo3d(r: &RenderData) -> bool {
    if r.scemode & R_MULTIVIEW == 0 {
        return false;
    }
    [STEREO_LEFT_NAME, STEREO_RIGHT_NAME].iter().all(|name| {
        find_view(r, name).is_some_and(|view| view.viewflag & SCE_VIEW_DISABLE == 0)
    })
}

pub fn multiview_is_render_view_active(r: &RenderData, view: &SceneRenderView) -> bool {
    if r.scemode & R_MULTIVIEW == 0 {
        return false;
    }
    if view.viewflag & SCE_VIEW_DISABLE != 0 {
        return false;
    }
    if r.views_format == SCE_VIEWS_FORMAT_MULTIVIEW {
        return true;
    }
    view.name == STEREO_LEFT_NAME || view.name == STEREO_RIGHT_NAME
}

pub fn multiview_is_render_view_first(r: &RenderData, viewname: Option<&str>) -> bool {
    if r.scemode & R_MULTIVIEW == 0 {
        return true;
    }
    let Some(viewname) = viewname.filter(|name| !name.is_empty()) else {
        return true;
    };
    for view in &r.views {
        if multiview_is_render_view_active(r, view) {
            return viewname == view.name;
        }
    }
    true
}

pub fn multiview_is_render_view_last(r: &RenderData, viewname: Option<&str>) -> bool {
    if r.scemode & R_MULTIVIEW == 0 {
        return true;
    }
    let Some(viewname) = viewname.filter(|name| !name.is_empty()) else {
        return true;
    };
    for view in r.views.iter().rev() {
        if multiview_is_render_view_active(r, view) {
            return viewname == view.name;
        }
    }
    true
}

/// The `view_id`-th active view.
pub fn multiview_render_view_findindex(r: &RenderData, view_id: usize) -> Option<&SceneRenderView> {
    if r.scemode & R_MULTIVIEW == 0 {
        return None;
    }
    r.views
        .iter()
        .filter(|view| multiview_is_render_view_active(r, view))
        .nth(view_id)
}

pub fn multiview_render_view_name(r: &RenderData, view_id: usize) -> &str {
    multiview_render_view_findindex(r, view_id)
        .map(|view| view.name.as_str())
        .unwrap_or("")
}

pub fn multiview_view_id(r: &RenderData, viewname: Option<&str>) -> usize {
    if r.scemode & R_MULTIVIEW == 0 {
        return 0;
    }
    let Some(viewname) = viewname.filter(|name| !name.is_empty()) else {
        return 0;
    };
    let mut id = 0;
    for view in &r.views {
        if multiview_is_render_view_active(r, view) {
            if view.name == viewname {
                return id;
            }
            id += 1;
        }
    }
    0
}

/// Insert a view suffix before the file extension: `render.png` with
/// suffix `_L` becomes `render_L.png`.
pub fn path_with_suffix(filepath: &str, suffix: &str) -> String {
    match filepath.rfind('.') {
        Some(dot) if dot > filepath.rfind('/').map_or(0, |slash| slash + 1) => {
            format!("{}{}{}", &filepath[..dot], suffix, &filepath[dot..])
        }
        _ => format!("{filepath}{suffix}"),
    }
}

pub fn multiview_filepath(view: &SceneRenderView, filepath: &str) -> String {
    path_with_suffix(filepath, &view.suffix)
}

pub fn multiview_view_filepath(r: &RenderData, filepath: &str, viewname: &str) -> String {
    let suffix = find_view(r, viewname).map_or(viewname, |view| view.suffix.as_str());
    path_with_suffix(filepath, suffix)
}

pub fn multiview_view_suffix<'a>(r: &'a RenderData, viewname: &'a str) -> &'a str {
    if viewname.is_empty() {
        return viewname;
    }
    find_view(r, viewname).map_or(viewname, |view| view.suffix.as_str())
}

pub fn multiview_view_id_suffix(r: &RenderData, view_id: usize) -> &str {
    if r.scemode & R_MULTIVIEW == 0 {
        return "";
    }
    let viewname = multiview_render_view_name(r, view_id);
    multiview_view_suffix(r, viewname)
}

/// Split a rendered file path into the prefix before a known active
/// view suffix and the extension (including the dot).
pub fn multiview_view_prefix<'a>(scene: &'a Scene, filepath: &'a str) -> (String, Option<&'a str>) {
    let Some(dot) = filepath.rfind('.') else {
        return (String::new(), None);
    };
    let (basename, ext) = filepath.split_at(dot);
    for view in &scene.r.views {
        if multiview_is_render_view_active(&scene.r, view)
            && !view.suffix.is_empty()
            && basename.ends_with(&view.suffix)
        {
            return (
                basename[..basename.len() - view.suffix.len()].to_string(),
                Some(ext),
            );
        }
    }
    (String::new(), Some(ext))
}

/// Number of video files multiview output produces.
pub fn multiview_num_videos(r: &RenderData, is_movie: bool, image_views_stereo3d: bool) -> usize {
    if !is_movie {
        return 0;
    }
    if r.scemode & R_MULTIVIEW == 0 {
        return 1;
    }
    if image_views_stereo3d {
        return 1;
    }
    multiview_num_views(r)
}

/// Pixels-per-meter in x/y, adjusted for non-square pixel aspect. A zero
/// base means "no density", but the factor ratio is still reported
/// upstream after zeroing; here zero base yields zeroes directly.
pub fn scene_ppm(r: &RenderData) -> [f64; 2] {
    if r.ppm_base == 0.0 {
        return [0.0, 0.0];
    }
    let (mut xasp, mut yasp) = (1.0f64, 1.0f64);
    if r.xasp < r.yasp {
        yasp = f64::from(r.xasp) / f64::from(r.yasp);
    } else if r.xasp > r.yasp {
        xasp = f64::from(r.yasp) / f64::from(r.xasp);
    }
    let ratio = f64::from(r.ppm_factor) / f64::from(r.ppm_base);
    [ratio * xasp, ratio * yasp]
}

/// Image metadata derived from render settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageMetadata {
    pub ppm: [f64; 2],
    pub frs_sec: i32,
    pub frs_sec_base: f32,
}

pub fn scene_image_metadata(r: &RenderData) -> ImageMetadata {
    ImageMetadata {
        ppm: scene_ppm(r),
        frs_sec: r.frs_sec,
        frs_sec_base: r.frs_sec_base,
    }
}

/// 3D cursor orientation helpers: quaternion `(w, x, y, z)` to and from
/// a rotation matrix, with a compatibility path that keeps the previous
/// quaternion's hemisphere.
pub fn quaternion_to_matrix3(q: [f32; 4]) -> [[f32; 3]; 3] {
    let [w, x, y, z] = q;
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y + w * z),
            2.0 * (x * z - w * y),
        ],
        [
            2.0 * (x * y - w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z + w * x),
        ],
        [
            2.0 * (x * z + w * y),
            2.0 * (y * z - w * x),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

pub fn quaternion_compat(q: [f32; 4], reference: [f32; 4]) -> [f32; 4] {
    let dot: f32 = q.iter().zip(reference).map(|(a, b)| a * b).sum();
    if dot < 0.0 {
        q.map(|v| -v)
    } else {
        q
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creation_defaults() {
        let scene = Scene::new("Scene", "/tmp/", 0);
        assert_eq!(scene.r.engine, ENGINE_EEVEE);
        assert_eq!(scene.r.views.len(), 2);
        assert_eq!(scene.r.views[0].name, STEREO_LEFT_NAME);
        assert_eq!(scene.r.views[0].suffix, STEREO_LEFT_SUFFIX);
        assert_eq!(scene.r.views[1].suffix, STEREO_RIGHT_SUFFIX);
        assert!(scene.has_view_layer("ViewLayer"));
        assert!(scene.unit.system_metric);
        assert!(scene
            .orientation_slots
            .iter()
            .all(|slot| slot.index_custom == -1));
    }

    #[test]
    fn frame_and_playback() {
        let mut scene = Scene::new("Scene", "", 0);
        scene.r.sfra = 1;
        scene.r.efra = 250;
        scene.r.psfra = 10;
        scene.r.pefra = 20;
        assert_eq!(scene.playback_range().start_frame, 1);
        scene.r.flag |= SCER_PRV_RANGE;
        assert_eq!(scene.playback_range(), ScenePlaybackRange {
            start_frame: 10,
            end_frame: 20
        });
        scene.r.cfra = 25;
        scene.frame_clamp_for_playback(true);
        assert_eq!(scene.r.cfra, 10);
        scene.r.cfra = 5;
        scene.frame_clamp_for_playback(false);
        assert_eq!(scene.r.cfra, 20);
        scene.frame_set(12.75);
        assert_eq!(scene.r.cfra, 12);
        assert!((scene.frame_get() - 12.75).abs() < 1e-6);
        assert_eq!(scene.frame_snap_by_seconds(1.0, 47.0), 48.0);
        assert_eq!(scene.frame_snap_by_seconds(1.0, 60.0), 72.0);
    }

    #[test]
    fn camera_switching_and_markers() {
        let mut scene = Scene::new("Scene", "", 0);
        scene.markers = vec![
            TimeMarker {
                name: "A".into(),
                frame: 10,
                camera: Some(1),
                camera_visibility_flag: 0,
            },
            TimeMarker {
                name: "B".into(),
                frame: 50,
                camera: Some(2),
                camera_visibility_flag: 0,
            },
            TimeMarker {
                name: "Hidden".into(),
                frame: 60,
                camera: Some(3),
                camera_visibility_flag: OB_HIDE_RENDER,
            },
        ];
        assert_eq!(scene.camera_switch_find(1), Some(1));
        assert_eq!(scene.camera_switch_find(49), Some(1));
        assert_eq!(scene.camera_switch_find(50), Some(2));
        assert_eq!(scene.camera_switch_find(100), Some(2));
        scene.r.mode |= R_NO_CAMERA_SWITCH;
        assert_eq!(scene.camera_switch_find(100), None);
        assert_eq!(scene.find_marker_name(50), Some("B"));
        assert_eq!(scene.find_last_marker_name(55), Some("B"));
        assert_eq!(scene.find_last_marker_name(5), None);
    }

    #[test]
    fn multiview_and_resolution() {
        let mut scene = Scene::new("Scene", "", 0);
        assert_eq!(multiview_num_views(&scene.r), 1);
        scene.r.scemode |= R_MULTIVIEW;
        assert_eq!(multiview_num_views(&scene.r), 2);
        assert!(multiview_is_stereo3d(&scene.r));
        assert!(multiview_is_render_view_first(&scene.r, Some("left")));
        assert!(multiview_is_render_view_last(&scene.r, Some("right")));
        assert_eq!(multiview_view_id(&scene.r, Some("right")), 1);
        assert_eq!(multiview_view_id_suffix(&scene.r, 0), "_L");
        assert_eq!(
            multiview_view_filepath(&scene.r, "/tmp/render.png", "left"),
            "/tmp/render_L.png"
        );
        let (prefix, ext) = multiview_view_prefix(&scene, "/tmp/render_L.png");
        assert_eq!(prefix, "/tmp/render");
        assert_eq!(ext, Some(".png"));

        scene.r.xsch = 1920;
        scene.r.ysch = 1080;
        scene.r.size = 50;
        assert_eq!(render_resolution(&scene.r, false), (960, 540));
        scene.r.mode |= R_BORDER | R_CROP;
        scene.r.border = Border {
            xmin: 0.25,
            xmax: 0.75,
            ymin: 0.0,
            ymax: 1.0,
        };
        assert_eq!(render_resolution(&scene.r, true), (480, 540));
    }

    #[test]
    fn removal_replacement_and_setscene() {
        let mut scenes = vec![
            Scene::new("A", "", 0),
            Scene::new("B", "", 0),
            Scene::new("C", "", 0),
        ];
        assert!(scene_can_be_removed(&scenes, 0));
        scenes[1].is_linked = true;
        scenes[2].is_linked = true;
        assert!(!scene_can_be_removed(&scenes, 0));
        assert!(scene_can_be_removed(&scenes, 1));
        assert_eq!(scene_find_replacement(&scenes, 1, None::<fn(&Scene) -> bool>), Some(0));

        // Chain 1 -> 2 -> 1 is a cycle.
        let resolve = |id: u64| match id {
            1 => Some(2),
            2 => Some(1),
            _ => None,
        };
        assert!(!scene_validate_setscene(Some(1), 2, resolve));
        assert!(scene_validate_setscene(Some(3), 2, resolve));
        assert!(scene_validate_setscene(None, 2, resolve));
    }

    #[test]
    fn orientation_slots_and_curves() {
        let mut slot = TransformOrientationSlot::default();
        orientation_slot_set_index(&mut slot, V3D_ORIENT_CUSTOM + 3);
        assert_eq!(slot.type_, V3D_ORIENT_CUSTOM);
        assert_eq!(orientation_slot_get_index(&slot), V3D_ORIENT_CUSTOM + 3);
        orientation_slot_set_index(&mut slot, 2);
        assert_eq!(slot.index_custom, -1);

        let cavity = sculpt_default_cavity_curve();
        assert!((cavity.evaluate(0.25) - 0.25).abs() < 1e-6);
        assert_eq!(cavity.evaluate(2.0), 1.0);
        let inverted = paint_default_curve_inverted();
        assert!((inverted.evaluate(0.25) - 0.75).abs() < 1e-6);
    }
}
