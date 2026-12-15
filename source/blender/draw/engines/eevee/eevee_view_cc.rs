// View implementation: sync, render sequence, post-fx and capture plans.
//
// Own-word Rust mirror: shader/pass descriptors, binding and state
// tables, and CPU-side logic over plain stand-in types. No GPU calls
// are made here; a backend consumes these descriptions later.
// Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_view.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 494;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: render sequencing and extent maths mirrored; pass submission to GPU is a descriptor list";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Extent { pub width: u32, pub height: u32 }
impl Extent {
    pub fn is_empty(&self) -> bool { self.width == 0 || self.height == 0 }
    pub fn scaled(&self, factor: f32) -> Self {
        Self { width: (self.width as f32 * factor).ceil().max(1.0) as u32,
               height: (self.height as f32 * factor).ceil().max(1.0) as u32 }
    }
}

/// Scene features deciding the render sequence for one sample.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderFeatures {
    pub shadows: bool,
    pub transparent: bool,
    pub volume: bool,
    pub raytracing: bool,
    pub motion_blur: bool,
    pub depth_of_field: bool,
    pub bloom: bool,
    pub ambient_occlusion: bool,
}

/// One step of the render sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderStep {
    ShadowUpdate, Prepass, GBuffer, DeferredLighting, Raytrace,
    Transparent, VolumeScatter, VolumeResolve, MotionBlur,
    DepthOfField, Bloom, FilmCombine,
}

/// Build the ordered step list for one sample. Post effects run
/// after all scene shading; film combine is always last because it
/// accumulates into the final buffer.
pub fn render_sequence(f: &RenderFeatures) -> Vec<RenderStep> {
    let mut steps = Vec::new();
    if f.shadows { steps.push(RenderStep::ShadowUpdate); }
    steps.push(RenderStep::Prepass);
    steps.push(RenderStep::GBuffer);
    steps.push(RenderStep::DeferredLighting);
    if f.raytracing { steps.push(RenderStep::Raytrace); }
    if f.volume {
        steps.push(RenderStep::VolumeScatter);
        steps.push(RenderStep::VolumeResolve);
    }
    if f.transparent { steps.push(RenderStep::Transparent); }
    if f.motion_blur { steps.push(RenderStep::MotionBlur); }
    if f.depth_of_field { steps.push(RenderStep::DepthOfField); }
    if f.bloom { steps.push(RenderStep::Bloom); }
    steps.push(RenderStep::FilmCombine);
    steps
}

/// Post-fx sub-sequence, in the order effects must composite.
pub fn postfx_sequence(f: &RenderFeatures) -> Vec<RenderStep> {
    render_sequence(f).into_iter().filter(|s| matches!(s,
        RenderStep::MotionBlur | RenderStep::DepthOfField | RenderStep::Bloom)).collect()
}

/// View sync result: render extent after overscan and resolution
/// scaling, plus whether anything must be reallocated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewSync {
    pub render_extent: Extent,
    pub reallocated: bool,
    pub sample_count: u32,
}
pub fn sync_view(
    display_extent: Extent,
    overscan: f32,
    resolution_scale: f32,
    previous_extent: Extent,
    sample_count: u32,
) -> ViewSync {
    // Upstream Film sync: scale the extent first, then add a scalar
    // overscan pixel count to both axes:
    // overscan_pixels = ceil(max(0, overscan) * reduce_max(extent))
    // (Film::overscan_pixels_get), render_extent += overscan * 2.
    let scaled = display_extent.scaled(resolution_scale.clamp(0.05, 4.0));
    let overscan_pixels =
        (overscan.max(0.0) * scaled.width.max(scaled.height) as f32).ceil() as u32;
    let render_extent = Extent {
        width: scaled.width + overscan_pixels * 2,
        height: scaled.height + overscan_pixels * 2,
    };
    ViewSync {
        reallocated: render_extent != previous_extent,
        render_extent,
        sample_count: sample_count.max(1),
    }
}

/// Progressive sampling state for viewport rendering: samples
/// accumulate until the target count or a scene change resets them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProgressiveSampling {
    pub sample_index: u32,
    pub sample_count: u32,
    pub converged: bool,
}
impl ProgressiveSampling {
    pub fn new(sample_count: u32) -> Self {
        Self { sample_index: 0, sample_count: sample_count.max(1), converged: false }
    }
    pub fn advance(&mut self) -> bool {
        if self.converged { return false; }
        self.sample_index += 1;
        if self.sample_index >= self.sample_count { self.converged = true; }
        true
    }
    pub fn reset(&mut self) { self.sample_index = 0; self.converged = false; }
    pub fn weight(&self) -> f32 {
        if self.sample_index == 0 { 1.0 } else { 1.0 / self.sample_index as f32 }
    }
}

/// Capture plans: world background and probe faces render through a
/// stripped-down sequence (no post-fx, no film accumulation).
pub fn render_world_plan() -> Vec<RenderStep> {
    vec![RenderStep::Prepass, RenderStep::DeferredLighting, RenderStep::FilmCombine]
}
pub fn render_probes_plan(face_count: u32) -> Vec<Vec<RenderStep>> {
    (0..face_count).map(|_| render_world_plan()).collect()
}

/// Whether a frame must re-render from scratch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameChange {
    pub camera_moved: bool,
    pub scene_changed: bool,
    pub settings_changed: bool,
    pub extent_changed: bool,
}
impl FrameChange {
    pub fn needs_reset(&self) -> bool {
        self.camera_moved || self.scene_changed
            || self.settings_changed || self.extent_changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sequence_ordering() {
        let f = RenderFeatures { shadows: true, transparent: true, volume: true,
                                 motion_blur: true, bloom: true,
                                 ..RenderFeatures::default() };
        let seq = render_sequence(&f);
        assert_eq!(seq.first(), Some(&RenderStep::ShadowUpdate));
        assert_eq!(seq.last(), Some(&RenderStep::FilmCombine));
        let pos = |s: RenderStep| seq.iter().position(|x| *x == s).unwrap();
        assert!(pos(RenderStep::VolumeResolve) < pos(RenderStep::Transparent));
        assert!(pos(RenderStep::Transparent) < pos(RenderStep::MotionBlur));
        assert_eq!(postfx_sequence(&f).len(), 2);
    }
    #[test]
    fn sync_extent_and_realloc() {
        let display = Extent { width: 100, height: 50 };
        let s = sync_view(display, 0.0, 1.0, display, 16);
        assert!(!s.reallocated);
        let s = sync_view(display, 0.1, 1.0, display, 16);
        assert!(s.reallocated);
        // ceil(0.1 * max(100, 50)) = 10 overscan pixels on every side.
        assert_eq!(s.render_extent, Extent { width: 120, height: 70 });
    }
    #[test]
    fn progressive_converges() {
        let mut p = ProgressiveSampling::new(3);
        assert!(p.advance() && p.advance() && p.advance());
        assert!(p.converged);
        assert!(!p.advance());
        p.reset();
        assert!(!p.converged);
    }
}
