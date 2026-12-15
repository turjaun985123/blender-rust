//! Conversion of `source/blender/render/RE_compositor.hh`: input data for
//! the final-render compositor and its execute/free entry points. The
//! compositor node evaluator is a stand-in trait; input validation and
//! cache lifetime are real.

pub const ORIGINAL_PATH: &str = "source/blender/render/RE_compositor.hh";
pub const ORIGINAL_LINES: u32 = 59;
pub const STATUS: &str =
    "written-partial: compositor node evaluation and GPU upload/readback are stand-ins";

/// Which side-effect outputs (viewer/file/...) an execution must produce.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SideEffectOutputTypes(pub u8);
impl SideEffectOutputTypes {
    pub const NONE: Self = Self(0);
    pub const VIEWER_NODE: Self = Self(1 << 0);
    pub const FILE_OUTPUT: Self = Self(1 << 1);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositorDevice { Cpu, Gpu }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositorPrecision { Auto, Full, Half }

#[derive(Clone, Debug)]
pub struct RenderDataStandIn {
    pub resolution: [i32; 2],
    pub size_percent: i32,
    pub device: CompositorDevice,
    pub precision: CompositorPrecision,
    pub proxy_preview_scale: f32,
    pub use_preview_scale: bool,
    pub adapt_to_render_scale: bool,
    pub cache_frames: bool,
}
impl Default for RenderDataStandIn {
    fn default() -> Self {
        RenderDataStandIn { resolution: [1920, 1080], size_percent: 100,
            device: CompositorDevice::Cpu, precision: CompositorPrecision::Auto,
            proxy_preview_scale: 100.0, use_preview_scale: false,
            adapt_to_render_scale: false, cache_frames: false }
    }
}
impl RenderDataStandIn {
    pub fn render_resolution(&self) -> [i32; 2] {
        [self.resolution[0] * self.size_percent / 100,
         self.resolution[1] * self.size_percent / 100]
    }
}

/// Everything one compositor execution needs, mirroring
/// CompositorInputData: render/scene identity, view, optional render
/// context (final render vs interactive), needed side effects, and
/// whether the user triggered it (enables canceling).
#[derive(Clone, Debug)]
pub struct CompositorInputData {
    pub render_id: i64,
    pub scene_id: i64,
    pub render_data: RenderDataStandIn,
    pub view_name: String,
    pub has_render_context: bool,
    pub needed_side_effects: SideEffectOutputTypes,
    pub triggered_by_user: bool,
}
impl CompositorInputData {
    pub fn new(render_id: i64, scene_id: i64) -> Self {
        CompositorInputData { render_id, scene_id,
            render_data: RenderDataStandIn::default(), view_name: String::new(),
            has_render_context: true,
            needed_side_effects: SideEffectOutputTypes::NONE,
            triggered_by_user: false }
    }
    pub fn supports_canceling(&self) -> bool { self.triggered_by_user }
    /// Auto precision: full for final renders, half otherwise.
    pub fn precision(&self) -> CompositorPrecision {
        match self.render_data.precision {
            CompositorPrecision::Auto =>
                if self.has_render_context { CompositorPrecision::Full }
                else { CompositorPrecision::Half },
            p => p,
        }
    }
    pub fn use_gpu(&self, gpu_supported: bool) -> bool {
        gpu_supported && self.render_data.device == CompositorDevice::Gpu
    }
    /// Proxy scale applies only to interactive preview, never final.
    pub fn proxy_scale(&self) -> f32 {
        if self.has_render_context || !self.render_data.use_preview_scale {
            1.0
        } else {
            self.render_data.proxy_preview_scale / 100.0
        }
    }
}

pub trait CompositorExecutor {
    fn execute(&mut self, input: &CompositorInputData);
    fn free_caches(&mut self);
}

/// Owns the per-render compositor cache; recreated when device or
/// precision changes between executions, freed explicitly.
#[derive(Default)]
pub struct RenderCompositorSlot {
    pub executor_present: bool,
    pub last_used_gpu: bool,
    pub last_precision: Option<CompositorPrecision>,
    pub executions: u64,
}
impl RenderCompositorSlot {
    pub fn needs_recreation(&self, input: &CompositorInputData, gpu_supported: bool) -> bool {
        self.executor_present
            && (input.use_gpu(gpu_supported) != self.last_used_gpu
                || Some(input.precision()) != self.last_precision)
    }
    pub fn execute<E: CompositorExecutor>(&mut self, input: &CompositorInputData,
                                           gpu_supported: bool, make: impl FnOnce() -> E,
                                           executor: &mut Option<E>) {
        if self.needs_recreation(input, gpu_supported) {
            if let Some(mut e) = executor.take() { e.free_caches(); }
            self.executor_present = false;
        }
        if executor.is_none() {
            *executor = Some(make());
            self.executor_present = true;
        }
        executor.as_mut().unwrap().execute(input);
        self.last_used_gpu = input.use_gpu(gpu_supported);
        self.last_precision = Some(input.precision());
        self.executions += 1;
    }
    pub fn free<E: CompositorExecutor>(&mut self, executor: &mut Option<E>) {
        if let Some(mut e) = executor.take() { e.free_caches(); }
        self.executor_present = false;
        self.last_precision = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { ran: u32, freed: u32 }
    impl CompositorExecutor for Fake {
        fn execute(&mut self, _i: &CompositorInputData) { self.ran += 1; }
        fn free_caches(&mut self) { self.freed += 1; }
    }
    #[test]
    fn precision_and_proxy_rules() {
        let mut input = CompositorInputData::new(1, 2);
        assert_eq!(input.precision(), CompositorPrecision::Full);
        assert_eq!(input.proxy_scale(), 1.0);
        input.has_render_context = false;
        input.render_data.use_preview_scale = true;
        input.render_data.proxy_preview_scale = 50.0;
        assert_eq!(input.precision(), CompositorPrecision::Half);
        assert_eq!(input.proxy_scale(), 0.5);
    }
    #[test]
    fn device_change_recreates() {
        let mut slot = RenderCompositorSlot::default();
        let mut exec: Option<Fake> = None;
        let mut input = CompositorInputData::new(1, 2);
        slot.execute(&input, true, Fake::default, &mut exec);
        input.render_data.device = CompositorDevice::Gpu;
        assert!(slot.needs_recreation(&input, true));
        slot.execute(&input, true, Fake::default, &mut exec);
        assert_eq!(slot.executions, 2);
        slot.free(&mut exec);
        assert!(exec.is_none());
    }
}
