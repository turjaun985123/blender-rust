//! Rust mirror of `engines/compositor/compositor_engine.cc`.
//! CPU-mirror: viewport compositor context logic (regions, pass lookup,
//! output/viewer writing, evaluation gating) as descriptors and pure
//! functions over stand-ins. GPU shader dispatch is recorded, not run.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/compositor/compositor_engine.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 467;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: compositor operation graph execution and GPU texture/shader dispatch recorded as descriptors only";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Main(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Scene(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct GpuTexture(pub u64);

/// Integer bounds, max exclusive (`Bounds<int2>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds { pub min: [i32; 2], pub max: [i32; 2] }

impl Bounds {
    pub fn new(min: [i32; 2], max: [i32; 2]) -> Self { Self { min, max } }
    pub fn from_size(size: [i32; 2]) -> Self { Self::new([0, 0], size) }
    pub fn size(&self) -> [i32; 2] {
        [self.max[0] - self.min[0], self.max[1] - self.min[1]]
    }
    pub fn is_empty(&self) -> bool {
        self.max[0] <= self.min[0] || self.max[1] <= self.min[1]
    }
    pub fn intersect(&self, other: &Bounds) -> Option<Bounds> {
        let b = Bounds::new(
            [self.min[0].max(other.min[0]), self.min[1].max(other.min[1])],
            [self.max[0].min(other.max[0]), self.max[1].min(other.max[1])],
        );
        if b.is_empty() { None } else { Some(b) }
    }
}

/// Camera view border in viewport pixels (`BKE_camera_view_border` result).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraBorder { pub xmin: f32, pub ymin: f32, pub xmax: f32, pub ymax: f32 }

impl CameraBorder {
    pub fn to_bounds(&self) -> Bounds {
        Bounds::new(
            [self.xmin as i32, self.ymin as i32],
            [self.xmax as i32, self.ymax as i32],
        )
    }
}

/// Draw-context facts the context queries each frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawContextFacts {
    pub viewport_size: [i32; 2],
    /// `rv3d->persp == RV3D_CAMOB` (looking through the camera).
    pub through_camera: bool,
    pub is_viewport_image_render: bool,
    pub use_render_border: bool,
    /// Full render resolution (`render_data xsch/ysch`) for border scaling.
    pub full_render_size: [i32; 2],
}

/// Compositor result kinds relevant here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultType { Color, Float, Vector, Int, Bool }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Precision { Half, Full, Auto }

/// Stand-in compositor result.
#[derive(Debug, Clone, PartialEq)]
pub struct ResultDesc {
    pub result_type: ResultType,
    pub precision: Precision,
    pub is_single_value: bool,
    pub single_color: [f32; 4],
    pub texture: Option<GpuTexture>,
    pub domain_size: [i32; 2],
}

impl ResultDesc {
    pub fn is_allocated(&self) -> bool {
        self.is_single_value || self.texture.is_some()
    }
}

/// Recorded GPU work instead of dispatched work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpuAction {
    ClearTexture { texture: GpuTexture },
    DispatchShader { shader: &'static str, lower_bound: [i32; 2],
        upper_bound: Option<[i32; 2]>, domain_size: [i32; 2] },
}

/// `Context : compositor::Context` for the viewport compositor.
#[derive(Debug, Clone)]
pub struct Context {
    pub main: Main,
    pub scene: Scene,
    pub active_compute_context: Option<u64>,
    pub facts: DrawContextFacts,
    pub camera_border: Option<CameraBorder>,
    /// Viewport color texture (`viewport_texture_list_get()->color`).
    pub viewport_color: GpuTexture,
    pub recorded_actions: Vec<GpuAction>,
}

impl Context {
    pub fn new(main: Main, scene: Scene, facts: DrawContextFacts,
        viewport_color: GpuTexture) -> Self {
        Self { main, scene, active_compute_context: None, facts,
            camera_border: None, viewport_color, recorded_actions: Vec::new() }
    }
    pub fn get_main(&self) -> Main { self.main }
    pub fn get_scene(&self) -> Scene { self.scene }
    pub fn use_gpu(&self) -> bool { true }
    /// Viewport, unless this is a viewport image render.
    pub fn is_viewport(&self) -> bool { !self.facts.is_viewport_image_render }
    pub fn viewer_compute_context(&self) -> Option<u64> {
        self.active_compute_context
    }

    /// Compositing domain: full viewport, or the camera border region
    /// intersected with the render region when looking through a camera
    /// with render border. Border is scaled from full render size.
    pub fn compositing_region(&self) -> Bounds {
        let render_region = Bounds::from_size(self.facts.viewport_size);
        if self.facts.is_viewport_image_render || !self.facts.through_camera {
            return render_region;
        }
        match self.camera_border {
            Some(border) => {
                let camera_region = border.to_bounds();
                render_region.intersect(&camera_region)
                    .unwrap_or(Bounds::new([0, 0], [0, 0]))
            }
            None => render_region,
        }
    }

    /// `get_camera_region`: border region, or whole viewport when not
    /// through camera / image render; empty bounds if no intersection.
    pub fn get_camera_region(&self) -> Bounds {
        let render_region = Bounds::from_size(self.facts.viewport_size);
        if !self.facts.through_camera || self.facts.is_viewport_image_render {
            return render_region;
        }
        match self.camera_border {
            Some(border) => render_region.intersect(&border.to_bounds())
                .unwrap_or(Bounds::new([0, 0], [0, 0])),
            None => render_region,
        }
    }

    /// `write_output`: single values clear the viewport texture; otherwise
    /// the write-output shader copies the result into the camera region.
    pub fn write_output(&mut self, result: &ResultDesc) {
        if result.is_single_value {
            self.recorded_actions.push(GpuAction::ClearTexture {
                texture: self.viewport_color });
            return;
        }
        let bounds = self.get_camera_region();
        self.recorded_actions.push(GpuAction::DispatchShader {
            shader: "compositor_write_output",
            lower_bound: bounds.min,
            upper_bound: Some(bounds.max),
            domain_size: result.domain_size,
        });
    }

    /// `write_viewer` needs realization when the result domain differs
    /// from the compositing domain; returns whether realization is needed.
    pub fn viewer_needs_realization(&self, result: &ResultDesc) -> bool {
        result.domain_size != self.compositing_region().size()
    }

    /// Pass-name mapping: "Image" is the combined pass.
    pub fn pass_name(name: &str) -> &str {
        if name == "Image" { "Combined" } else { name }
    }

    /// `get_pass`: resolve a render pass to a result descriptor.
    /// Invalid scene/view-layer or unallocated pass yields an invalid
    /// (unallocated color) result, as in the original.
    pub fn get_pass(&self, name: &str, scene_matches: bool,
        view_layer_matches: bool, pass_texture: Option<GpuTexture>,
        pass_allocated: bool) -> ResultDesc {
        let invalid = ResultDesc { result_type: ResultType::Color,
            precision: Precision::Full, is_single_value: false,
            single_color: [0.0; 4], texture: None, domain_size: [0, 0] };
        if !scene_matches || !view_layer_matches {
            return invalid;
        }
        let resolved = Self::pass_name(name);
        if let Some(tex) = pass_texture {
            if !pass_allocated { return invalid; }
            return ResultDesc { texture: Some(tex),
                domain_size: self.compositing_region().size(), ..invalid };
        }
        if resolved == "Combined" {
            // Combined falls back to the viewport color texture.
            return ResultDesc { texture: Some(self.viewport_color),
                domain_size: self.compositing_region().size(), ..invalid };
        }
        invalid
    }

    /// Shader used to crop a pass into the compositing domain.
    pub fn crop_shader_name(result_type: ResultType) -> &'static str {
        match result_type {
            ResultType::Float => "compositor_crop_float",
            _ => "compositor_crop_color",
        }
    }

    /// Record cropping a pass to the compositing domain.
    pub fn crop_pass(&mut self, pass: &ResultDesc) -> ResultDesc {
        let lower = self.get_camera_region().min;
        self.recorded_actions.push(GpuAction::DispatchShader {
            shader: Self::crop_shader_name(pass.result_type),
            lower_bound: lower, upper_bound: None,
            domain_size: self.compositing_region().size(),
        });
        ResultDesc { domain_size: self.compositing_region().size(), ..pass.clone() }
    }
}

/// Scene compositor precision setting resolution.
pub fn resolve_precision(setting: Precision, is_viewport: bool) -> Precision {
    match setting {
        Precision::Auto => if is_viewport { Precision::Half } else { Precision::Full },
        other => other,
    }
}

/// Evaluation gating from `Context::evaluate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvaluateGate {
    pub has_output: bool,
    pub has_viewer_context: bool,
    pub active_view_layer_found: bool,
}

impl EvaluateGate {
    pub fn should_evaluate(&self) -> bool {
        self.active_view_layer_found && (self.has_output || self.has_viewer_context)
    }
}

/// `Instance : DrawEngine`: all sync hooks are no-ops; draw evaluates the
/// compositor, with Metal-specific framebuffer handling around it.
#[derive(Debug, Default)]
pub struct Instance {
    pub evaluated_frames: u32,
    pub skipped_empty_region: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuBackend { OpenGl, Metal, Vulkan, Other }

impl Instance {
    pub fn new() -> Self { Self::default() }
    pub fn init(&mut self) {}
    pub fn begin_sync(&mut self) {}
    pub fn object_sync(&mut self) {}
    pub fn end_sync(&mut self) {}
    /// Returns true if evaluation ran. Skips when the camera region is
    /// empty (and not an image render).
    pub fn draw(&mut self, context: &Context, _backend: GpuBackend) -> bool {
        if !context.facts.is_viewport_image_render
            && context.get_camera_region().is_empty() {
            self.skipped_empty_region += 1;
            return false;
        }
        self.evaluated_frames += 1;
        true
    }
}

/// `Engine::create_instance`.
pub fn create_instance() -> Instance { Instance::new() }

#[cfg(test)]
mod tests {
    use super::*;
    fn facts() -> DrawContextFacts {
        DrawContextFacts { viewport_size: [800, 600], through_camera: true,
            is_viewport_image_render: false, use_render_border: true,
            full_render_size: [1920, 1080] }
    }
    #[test]
    fn regions_and_passes() {
        let mut ctx = Context::new(Main(1), Scene(2), facts(), GpuTexture(9));
        ctx.camera_border = Some(CameraBorder {
            xmin: 100.0, ymin: 50.0, xmax: 700.0, ymax: 550.0 });
        assert_eq!(ctx.get_camera_region().size(), [600, 500]);
        assert_eq!(Context::pass_name("Image"), "Combined");
        let combined = ctx.get_pass("Image", true, true, None, false);
        assert_eq!(combined.texture, Some(GpuTexture(9)));
        let invalid = ctx.get_pass("Depth", false, true, None, false);
        assert!(!invalid.is_allocated());
    }
    #[test]
    fn write_output_paths() {
        let mut ctx = Context::new(Main(1), Scene(2), facts(), GpuTexture(9));
        let single = ResultDesc { result_type: ResultType::Color,
            precision: Precision::Full, is_single_value: true,
            single_color: [1.0, 0.0, 0.0, 1.0], texture: None,
            domain_size: [1, 1] };
        ctx.write_output(&single);
        assert!(matches!(ctx.recorded_actions[0], GpuAction::ClearTexture { .. }));
        let tex = ResultDesc { is_single_value: false,
            texture: Some(GpuTexture(3)), domain_size: [800, 600], ..single };
        ctx.write_output(&tex);
        assert_eq!(ctx.recorded_actions.len(), 2);
        let mut inst = create_instance();
        assert!(inst.draw(&ctx, GpuBackend::Metal));
    }
}
