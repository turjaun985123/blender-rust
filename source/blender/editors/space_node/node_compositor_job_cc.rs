//! Interactive compositor job: scheduling decision, side-effect output
//! needs, GPU feasibility, job flags and the init/start/complete/cancel
//! lifecycle as an explicit state machine over stand-in types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_compositor_job.cc";
pub const ORIGINAL_LINES: u32 = 318;
pub const STATUS: &str =
    "written-partial: depsgraph/render/GPU execution modelled as lifecycle effects, not performed";

pub const JOB_NAME: &str = "Compositing...";
pub const VIEWER_IMAGE_NAME: &str = "Viewer Node";
pub const RENDER_RESULT_NAME: &str = "Render Result";
/// Largest render dimension the GPU compositor accepts as a texture.
pub const GPU_MAX_DIMENSION: i32 = 8192;
pub const JOB_TIMER_SECONDS: f64 = 0.1;
pub const PREVIEW_DEPSGRAPH_NAME: &str = "COMPOSITOR";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompositorDevice {
    Cpu,
    Gpu,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SideEffectOutputs {
    pub viewer_node: bool,
    pub node_previews: bool,
}

impl SideEffectOutputs {
    pub const NONE: Self = Self { viewer_node: false, node_previews: false };
    pub fn is_none(&self) -> bool {
        !self.viewer_node && !self.node_previews
    }
    pub fn union(self, other: Self) -> Self {
        Self {
            viewer_node: self.viewer_node || other.viewer_node,
            node_previews: self.node_previews || other.node_previews,
        }
    }
    /// Previews alone are not worth computing: they need another output.
    pub fn normalized(self) -> Self {
        if self.node_previews && !self.viewer_node {
            Self::NONE
        } else {
            self
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AreaVisibility {
    pub viewer_visible: bool,
    pub previews_visible: bool,
}

pub fn get_needed_side_effect_outputs(
    background: bool,
    areas: &[AreaVisibility],
) -> SideEffectOutputs {
    if background {
        return SideEffectOutputs::NONE;
    }
    let mut needed = SideEffectOutputs::NONE;
    for area in areas {
        needed = needed.union(SideEffectOutputs {
            viewer_node: area.viewer_visible,
            node_previews: area.previews_visible,
        });
        if needed.viewer_node && needed.node_previews {
            return needed;
        }
    }
    needed.normalized()
}

pub fn is_compositing_possible(
    device: CompositorDevice,
    width: i32,
    height: i32,
) -> Result<(), &'static str> {
    if device != CompositorDevice::Gpu {
        return Ok(());
    }
    if width > GPU_MAX_DIMENSION || height > GPU_MAX_DIMENSION {
        return Err("Render size too large for GPU, use CPU compositor instead");
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobFlags {
    pub exclusive_render: bool,
    pub report_progress: bool,
}

pub fn get_job_flags(triggered_by_user: bool) -> JobFlags {
    JobFlags { exclusive_render: true, report_progress: triggered_by_user }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleDecision {
    /// Background mode or a render is already running.
    SkipSilently,
    /// No enabled effect: clear the stale viewer image instead.
    ClearViewerImage,
    /// GPU texture limit exceeded; an error was reported.
    ReportTooLarge,
    /// Nothing visible needs the result.
    NothingNeeded,
    StartJob { flags: JobFlags, outputs: SideEffectOutputs },
}

#[derive(Debug, Clone, Copy)]
pub struct SceneState {
    pub background: bool,
    pub rendering: bool,
    pub preview_enabled: bool,
    pub device: CompositorDevice,
    pub width: i32,
    pub height: i32,
}

pub fn ed_node_compositor_job_decision(
    scene: &SceneState,
    areas: &[AreaVisibility],
    triggered_by_user: bool,
) -> ScheduleDecision {
    if scene.background || scene.rendering {
        return ScheduleDecision::SkipSilently;
    }
    if !scene.preview_enabled {
        return ScheduleDecision::ClearViewerImage;
    }
    if is_compositing_possible(scene.device, scene.width, scene.height).is_err() {
        return ScheduleDecision::ReportTooLarge;
    }
    let outputs = get_needed_side_effect_outputs(scene.background, areas);
    if outputs.is_none() {
        return ScheduleDecision::NothingNeeded;
    }
    ScheduleDecision::StartJob { flags: get_job_flags(triggered_by_user), outputs }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallbackEvent {
    CompositePre,
    CompositePost,
    CompositeCancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobPhase {
    Created,
    Initialized,
    Running,
    Completed,
    Cancelled,
}

/// Stand-in for the job payload plus the side effects each callback emits.
#[derive(Debug, Clone)]
pub struct CompositorJob {
    pub scene_name: String,
    pub view_layer_name: String,
    pub needed_side_effect_outputs: SideEffectOutputs,
    pub triggered_by_user: bool,
    pub phase: JobPhase,
    pub preview_depsgraph_exists: bool,
    pub preview_view_layer_name: Option<String>,
    pub animation_playback_suspended: bool,
    pub events: Vec<CallbackEvent>,
    pub multiview_views: Vec<String>,
}

impl CompositorJob {
    pub fn new(
        scene_name: impl Into<String>,
        view_layer_name: impl Into<String>,
        outputs: SideEffectOutputs,
        triggered_by_user: bool,
    ) -> Self {
        Self {
            scene_name: scene_name.into(),
            view_layer_name: view_layer_name.into(),
            needed_side_effect_outputs: outputs,
            triggered_by_user,
            phase: JobPhase::Created,
            preview_depsgraph_exists: false,
            preview_view_layer_name: None,
            animation_playback_suspended: false,
            events: Vec::new(),
            multiview_views: Vec::new(),
        }
    }

    /// Creates the preview depsgraph if needed, retargets it when the view
    /// layer changed, and suspends animation playback for the duration.
    /// Returns whether a GPU context must be ensured.
    pub fn init(&mut self, device: CompositorDevice) -> bool {
        if !self.preview_depsgraph_exists {
            self.preview_depsgraph_exists = true;
            self.preview_view_layer_name = Some(self.view_layer_name.clone());
        } else if self.preview_view_layer_name.as_deref() != Some(&self.view_layer_name) {
            self.preview_view_layer_name = Some(self.view_layer_name.clone());
        }
        self.animation_playback_suspended = true;
        self.phase = JobPhase::Initialized;
        device == CompositorDevice::Gpu
    }

    /// Executes once, or once per active render view in multiview mode.
    /// Returns the view names executed (`""` for the single-view case).
    pub fn start(&mut self, stop_requested: bool, global_break: bool) -> Vec<String> {
        self.events.push(CallbackEvent::CompositePre);
        self.phase = JobPhase::Running;
        if stop_requested || global_break {
            return Vec::new();
        }
        if self.multiview_views.is_empty() {
            vec![String::new()]
        } else {
            self.multiview_views.clone()
        }
    }

    pub fn complete(&mut self) {
        self.events.push(CallbackEvent::CompositePost);
        self.animation_playback_suspended = false;
        self.phase = JobPhase::Completed;
    }

    pub fn cancel(&mut self) {
        self.events.push(CallbackEvent::CompositeCancel);
        self.animation_playback_suspended = false;
        self.phase = JobPhase::Cancelled;
    }
}

/// Clearing the viewer: kill any running composite job for the scene, free
/// the viewer buffers and notify that the result changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClearViewerPlan {
    pub kill_running_job: bool,
    pub free_viewer_buffers: bool,
    pub notify_result_changed: bool,
}

pub fn clear_viewer_image_plan() -> ClearViewerPlan {
    ClearViewerPlan {
        kill_running_job: true,
        free_viewer_buffers: true,
        notify_result_changed: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene() -> SceneState {
        SceneState {
            background: false,
            rendering: false,
            preview_enabled: true,
            device: CompositorDevice::Cpu,
            width: 1920,
            height: 1080,
        }
    }

    #[test]
    fn needed_outputs_rules() {
        let previews_only = [AreaVisibility { viewer_visible: false, previews_visible: true }];
        assert!(get_needed_side_effect_outputs(false, &previews_only).is_none());
        let both = [
            AreaVisibility { viewer_visible: true, previews_visible: false },
            AreaVisibility { viewer_visible: false, previews_visible: true },
        ];
        let needed = get_needed_side_effect_outputs(false, &both);
        assert!(needed.viewer_node && needed.node_previews);
        assert!(get_needed_side_effect_outputs(true, &both).is_none());
    }

    #[test]
    fn decision_order() {
        let areas = [AreaVisibility { viewer_visible: true, previews_visible: false }];
        assert!(matches!(
            ed_node_compositor_job_decision(&scene(), &areas, true),
            ScheduleDecision::StartJob { flags: JobFlags { report_progress: true, .. }, .. }
        ));
        let mut s = scene();
        s.preview_enabled = false;
        assert_eq!(ed_node_compositor_job_decision(&s, &areas, false),
                   ScheduleDecision::ClearViewerImage);
        s = scene();
        s.device = CompositorDevice::Gpu;
        s.width = 9000;
        assert_eq!(ed_node_compositor_job_decision(&s, &areas, false),
                   ScheduleDecision::ReportTooLarge);
        s = scene();
        s.background = true;
        assert_eq!(ed_node_compositor_job_decision(&s, &areas, false),
                   ScheduleDecision::SkipSilently);
    }

    #[test]
    fn lifecycle() {
        let mut job = CompositorJob::new("Scene", "ViewLayer", SideEffectOutputs {
            viewer_node: true, node_previews: false }, false);
        assert!(!job.init(CompositorDevice::Cpu));
        assert!(job.animation_playback_suspended);
        assert_eq!(job.start(false, false), vec![String::new()]);
        job.complete();
        assert!(!job.animation_playback_suspended);
        assert_eq!(job.events, vec![CallbackEvent::CompositePre, CallbackEvent::CompositePost]);
    }
}
