//! Conversion of `source/blender/render/intern/compositor.cc`: final-
//! render compositor context — pass lookup/conversion, output and
//! viewer writing, proxy/domain computation, frame cache, evaluation
//! orchestration and the per-render Compositor with recreation on
//! device/precision change. Node evaluation and GPU textures are
//! stand-ins (pixel buffers); context logic follows upstream.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/compositor.cc";
pub const ORIGINAL_LINES: u32 = 961;
pub const STATUS: &str =
    "written-partial: compositor node operations and GPU textures are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultType { Float, Float2, Float3, Float4, Color }
impl ResultType {
    pub fn channels(self) -> usize {
        match self {
            ResultType::Float => 1,
            ResultType::Float2 => 2,
            ResultType::Float3 => 3,
            ResultType::Float4 | ResultType::Color => 4,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultPrecision { Half, Full }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompositorDevice { Cpu, Gpu }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrecisionSetting { Auto, Full }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation { Linear, Nearest }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SideEffectOutputTypes(pub u8);
impl SideEffectOutputTypes {
    pub const VIEWER_NODE: Self = Self(1 << 0);
    pub const FILE_OUTPUT: Self = Self(1 << 1);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}

#[derive(Clone, Debug, Default)]
pub struct Domain {
    pub size: [i32; 2],
    pub pixel_size: [f32; 2],
    pub transformation_scale: [f32; 2],
    pub interpolation: Interpolation,
}
impl Default for Interpolation {
    fn default() -> Self { Interpolation::Linear }
}

#[derive(Clone, Debug, Default)]
pub struct CryptomatteMeta {
    pub manifest: String,
    pub hash: String,
    pub conversion: String,
}
impl CryptomatteMeta {
    pub fn is_cryptomatte_layer(&self) -> bool { !self.manifest.is_empty() }
}

/// Compositor result value: single colour or a pixel buffer.
#[derive(Clone, Debug)]
pub struct CompResult {
    pub result_type: ResultType,
    pub precision: ResultPrecision,
    pub size: [i32; 2],
    pub data: Vec<f32>,
    pub single_value: Option<[f32; 4]>,
    pub invalid: bool,
    pub domain: Domain,
    pub cryptomatte: CryptomatteMeta,
}
impl CompResult {
    pub fn new(result_type: ResultType, precision: ResultPrecision) -> Self {
        CompResult { result_type, precision, size: [0, 0], data: Vec::new(),
            single_value: None, invalid: false, domain: Domain::default(),
            cryptomatte: CryptomatteMeta::default() }
    }
    pub fn allocate_invalid(&mut self) { self.invalid = true; }
    pub fn is_single_value(&self) -> bool { self.single_value.is_some() }
    pub fn single_color(&self) -> [f32; 4] {
        self.single_value.unwrap_or([0.0, 0.0, 0.0, 1.0])
    }
    /// Materialise as RGBA pixels at `size` (single value fills).
    pub fn to_rgba(&self, size: [i32; 2]) -> Vec<f32> {
        let n = (size[0].max(0) * size[1].max(0)) as usize;
        if self.invalid {
            return vec![0.0; n * 4];
        }
        if let Some(c) = self.single_value {
            return c.iter().copied().cycle().take(n * 4).collect();
        }
        convert_channels(&self.data, self.result_type.channels(), 4, n)
    }
}

/// Channel conversion between result types (ConversionOperation).
pub fn convert_channels(data: &[f32], from_ch: usize, to_ch: usize,
                        pixels: usize) -> Vec<f32> {
    let mut out = vec![0.0; pixels * to_ch];
    for i in 0..pixels {
        for c in 0..to_ch {
            out[i * to_ch + c] = if c < from_ch {
                data.get(i * from_ch + c).copied().unwrap_or(0.0)
            } else if c == 3 {
                1.0 // alpha defaults opaque
            } else if from_ch == 1 {
                data.get(i).copied().unwrap_or(0.0) // gray broadcast
            } else {
                0.0
            };
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct RenderPassStandIn {
    pub name: String,
    pub channels: i32,
    pub chan_id: String,
    pub view: String,
    pub size: [i32; 2],
    pub float_data: Option<Vec<f32>>,
    pub gpu_texture: bool,
}
#[derive(Clone, Debug, Default)]
pub struct RenderLayerStandIn {
    pub name: String,
    pub passes: Vec<RenderPassStandIn>,
}
#[derive(Clone, Debug, Default)]
pub struct RenderResultStandIn {
    pub rectx: i32,
    pub recty: i32,
    pub layers: Vec<RenderLayerStandIn>,
    pub views: Vec<String>,
    pub have_combined: bool,
    pub stamp: Vec<(String, String)>,
    pub output: HashMap<String, Vec<f32>>,
}
impl RenderResultStandIn {
    pub fn layer(&self, name: &str) -> Option<&RenderLayerStandIn> {
        self.layers.iter().find(|l| l.name == name)
    }
}

/// Pass data type: raw storage type (XYZW is Float4, else Color).
pub fn pass_data_type(channels: i32, chan_id: &str) -> Option<ResultType> {
    match channels {
        1 => Some(ResultType::Float),
        2 => Some(ResultType::Float2),
        3 => Some(ResultType::Float3),
        4 => Some(if chan_id == "XYZW" { ResultType::Float4 }
                  else { ResultType::Color }),
        _ => None,
    }
}
/// Pass semantic type: RGB triplets are Color.
pub fn pass_type(channels: i32, chan_id: &str) -> Option<ResultType> {
    match channels {
        1 => Some(ResultType::Float),
        2 => Some(ResultType::Float2),
        3 => Some(if chan_id == "RGB" { ResultType::Color }
                  else { ResultType::Float3 }),
        4 => Some(if chan_id == "XYZW" { ResultType::Float4 }
                  else { ResultType::Color }),
        _ => None,
    }
}

/// Cryptomatte layer name from "Layer.Pass" combined name, if the pass
/// part carries a cryptomatte suffix.
pub fn cryptomatte_layer_name(combined: &str) -> Option<String> {
    let (layer, pass) = combined.split_once('.')?;
    if pass.starts_with("Crypto") {
        Some(format!("{layer}.{pass}"))
    } else {
        None
    }
}
pub fn cryptomatte_meta_key(layer: &str, kind: &str) -> String {
    format!("cryptomatte/{layer}/{kind}")
}

#[derive(Clone, Debug)]
pub struct RenderDataStandIn {
    pub resolution: [i32; 2],
    pub size_percent: i32,
    pub device: CompositorDevice,
    pub precision: PrecisionSetting,
    pub proxy_preview_scale: f32,
    pub use_preview_scale: bool,
    pub adapt_to_render_scale: bool,
    pub cache_frames: bool,
}
impl Default for RenderDataStandIn {
    fn default() -> Self {
        RenderDataStandIn { resolution: [1920, 1080], size_percent: 100,
            device: CompositorDevice::Cpu, precision: PrecisionSetting::Auto,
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

#[derive(Clone, Debug)]
pub struct CompositorInputData {
    pub scene_id: i64,
    pub view_layers: Vec<String>,
    pub render_data: RenderDataStandIn,
    pub view_name: String,
    pub has_render_context: bool,
    pub needed_side_effects: SideEffectOutputTypes,
    pub triggered_by_user: bool,
    pub frame_number: i32,
    pub view_identifier: i32,
    pub time_dependent_effects: bool,
    pub viewer_exists: bool,
}

/// Frame cache keyed by (frame, view identifier).
#[derive(Default)]
pub struct FrameCache {
    frames: HashMap<(i32, i32), Vec<f32>>,
}
impl FrameCache {
    pub fn get_frame(&self, frame: i32, view: i32) -> Option<&Vec<f32>> {
        self.frames.get(&(frame, view))
    }
    pub fn put_frame(&mut self, frame: i32, view: i32, data: Vec<f32>) {
        self.frames.insert((frame, view), data);
    }
    pub fn clear(&mut self) { self.frames.clear(); }
}

pub struct Context {
    pub input: CompositorInputData,
    pub gpu_supported: bool,
    pub viewer_was_written: bool,
    pub cached_gpu_passes: usize,
    pub cached_cpu_passes: usize,
    pub result_has_gpu_texture_caches: bool,
    pub canceled: bool,
    pub viewer_image: Option<Vec<f32>>,
    pub viewer_size: [i32; 2],
    pub stale_viewer_freed: bool,
    pub eval_log_resets: u64,
}
impl Context {
    pub fn new(input: CompositorInputData) -> Self {
        Context { input, gpu_supported: true, viewer_was_written: false,
            cached_gpu_passes: 0, cached_cpu_passes: 0,
            result_has_gpu_texture_caches: false, canceled: false,
            viewer_image: None, viewer_size: [0, 0],
            stale_viewer_freed: false, eval_log_resets: 0 }
    }
    pub fn use_gpu(&self) -> bool {
        self.gpu_supported && self.input.render_data.device == CompositorDevice::Gpu
    }
    pub fn precision(&self) -> ResultPrecision {
        match self.input.render_data.precision {
            PrecisionSetting::Full => ResultPrecision::Full,
            PrecisionSetting::Auto => {
                if self.input.has_render_context { ResultPrecision::Full }
                else { ResultPrecision::Half }
            }
        }
    }
    pub fn needed_side_effects(&self) -> SideEffectOutputTypes {
        self.input.needed_side_effects
    }
    pub fn supports_canceling(&self) -> bool { self.input.triggered_by_user }
    pub fn is_canceled(&self) -> bool { self.canceled }
    pub fn view_name(&self) -> &str { &self.input.view_name }

    /// Existing render result size wins over render settings.
    pub fn render_size(&self, result: Option<&RenderResultStandIn>) -> [i32; 2] {
        match result {
            Some(rr) => [rr.rectx, rr.recty],
            None => self.input.render_data.render_resolution(),
        }
    }
    pub fn proxy_scale(&self) -> f32 {
        if self.input.has_render_context
            || !self.input.render_data.use_preview_scale {
            1.0
        } else {
            self.input.render_data.proxy_preview_scale / 100.0
        }
    }
    pub fn compositing_domain(&self, result: Option<&RenderResultStandIn>) -> Domain {
        let proxy = self.proxy_scale();
        let mut domain = Domain { size: self.render_size(result),
            pixel_size: [proxy, proxy],
            transformation_scale: [proxy, proxy],
            interpolation: Interpolation::Linear };
        if self.input.render_data.adapt_to_render_scale {
            let s = self.input.render_data.size_percent as f32 / 100.0;
            domain.pixel_size = [domain.pixel_size[0] * s,
                                 domain.pixel_size[1] * s];
        }
        domain
    }

    fn invalid_pass(&self) -> CompResult {
        let mut r = CompResult::new(ResultType::Color, self.precision());
        r.allocate_invalid();
        r
    }

    /// Fetch a render pass as a compositor result ("Image" aliases
    /// "Combined"), converting storage type to semantic type and
    /// attaching cryptomatte metadata from stamp data.
    pub fn get_pass(&mut self, result: Option<&RenderResultStandIn>,
                    view_layer_id: usize, name: &str) -> CompResult {
        let pass_name = if name == "Image" { "Combined" } else { name };
        let Some(rr) = result else { return self.invalid_pass() };
        let Some(layer_name) = self.input.view_layers.get(view_layer_id)
            else { return self.invalid_pass() };
        let Some(layer) = rr.layer(layer_name) else { return self.invalid_pass() };
        let Some(pass) = layer.passes.iter().find(|p| p.name == pass_name
            && (self.input.view_name.is_empty() || p.view == self.input.view_name))
            else { return self.invalid_pass() };
        let Some(data) = &pass.float_data else { return self.invalid_pass() };
        let (Some(data_type), Some(semantic_type)) =
            (pass_data_type(pass.channels, &pass.chan_id),
             pass_type(pass.channels, &pass.chan_id))
            else { return self.invalid_pass() };
        if self.use_gpu() {
            self.cached_gpu_passes += 1;
            self.result_has_gpu_texture_caches = true;
        } else {
            self.cached_cpu_passes += 1;
        }
        let pixels = (pass.size[0].max(0) * pass.size[1].max(0)) as usize;
        let converted = if data_type != semantic_type {
            convert_channels(data, data_type.channels(),
                             semantic_type.channels(), pixels)
        } else {
            data.clone()
        };
        let domain = self.compositing_domain(Some(rr));
        let mut out = CompResult::new(semantic_type, self.precision());
        out.size = pass.size;
        out.data = converted;
        out.domain.pixel_size = domain.pixel_size;
        out.domain.transformation_scale = domain.transformation_scale;
        out.domain.size = domain.size;
        // Cryptomatte metadata from stamp entries.
        let combined = format!("{layer_name}.{pass_name}");
        if let Some(crypto_layer) = cryptomatte_layer_name(&combined) {
            for (key, value) in &rr.stamp {
                if *key == cryptomatte_meta_key(&crypto_layer, "manifest") {
                    out.cryptomatte.manifest = value.clone();
                } else if *key == cryptomatte_meta_key(&crypto_layer, "hash") {
                    out.cryptomatte.hash = value.clone();
                } else if *key == cryptomatte_meta_key(&crypto_layer, "conversion") {
                    out.cryptomatte.conversion = value.clone();
                }
            }
        }
        if out.cryptomatte.is_cryptomatte_layer() {
            out.domain.interpolation = Interpolation::Nearest;
        }
        out
    }

    /// Write final output into the render result's view image.
    pub fn write_output(&mut self, result: &CompResult,
                        rr: &mut RenderResultStandIn) {
        let size = [rr.rectx, rr.recty];
        rr.have_combined = true;
        let view = if self.input.view_name.is_empty() {
            rr.views.first().cloned().unwrap_or_default()
        } else {
            self.input.view_name.clone()
        };
        rr.output.insert(view, result.to_rgba(size));
    }

    pub fn should_cache_viewer_result(&self) -> bool {
        self.input.render_data.cache_frames
            && !self.input.has_render_context
            && self.input.time_dependent_effects
    }

    pub fn write_viewer(&mut self, result: &CompResult,
                        cache: &mut FrameCache) {
        let size = if result.size == [0, 0] {
            self.render_size(None)
        } else {
            result.size
        };
        self.viewer_image = Some(result.to_rgba(size));
        self.viewer_size = size;
        self.viewer_was_written = true;
        if self.should_cache_viewer_result() {
            if let Some(img) = &self.viewer_image {
                cache.put_frame(self.input.frame_number,
                                self.input.view_identifier, img.clone());
            }
        }
    }

    /// Serve the viewer from the frame cache when present.
    pub fn write_frame_cache(&mut self, cache: &FrameCache) -> bool {
        if !self.should_cache_viewer_result() { return false; }
        match cache.get_frame(self.input.frame_number,
                              self.input.view_identifier) {
            Some(data) => {
                self.viewer_image = Some(data.clone());
                self.viewer_was_written = true;
                true
            }
            None => false,
        }
    }

    /// Full evaluation: cache shortcut, effects operation over the
    /// Combined pass, viewer/output side effects, stale-viewer cleanup.
    pub fn evaluate(&mut self, rr: &mut RenderResultStandIn,
                    cache: &mut FrameCache,
                    effects: impl FnOnce(&mut Context, CompResult)
                        -> Option<CompResult>) {
        if self.write_frame_cache(cache) { return; }
        self.eval_log_resets += 1;
        self.viewer_was_written = false;
        let combined = self.get_pass(Some(&rr.clone_shallow()), 0, "Combined");
        let needs_viewer = self.needed_side_effects()
            .contains(SideEffectOutputTypes::VIEWER_NODE);
        let output = effects(self, combined);
        match output {
            None => {
                self.maybe_free_stale_viewer(needs_viewer);
            }
            Some(result) => {
                if !self.input.viewer_exists && needs_viewer {
                    self.write_viewer(&result, cache);
                }
                if self.input.has_render_context {
                    self.write_output(&result, rr);
                }
                self.maybe_free_stale_viewer(needs_viewer);
            }
        }
    }
    fn maybe_free_stale_viewer(&mut self, needs_viewer: bool) {
        if self.input.viewer_exists && needs_viewer
            && !self.viewer_was_written && !self.is_canceled() {
            self.viewer_image = None;
            self.stale_viewer_freed = true;
        }
    }
}

impl RenderResultStandIn {
    fn clone_shallow(&self) -> RenderResultStandIn { self.clone() }
}

/// Per-render compositor: owns caches, remembers last device/precision
/// for recreation checks and correct-context freeing.
#[derive(Default)]
pub struct Compositor {
    pub last_evaluation_used_gpu: bool,
    pub last_evaluation_precision: Option<ResultPrecision>,
    pub cache_resets: u64,
    pub evaluations: u64,
    pub gpu_context_events: Vec<&'static str>,
}
impl Compositor {
    pub fn needs_to_be_recreated(&self, input: &CompositorInputData,
                                 gpu_supported: bool) -> bool {
        let ctx = Context { gpu_supported, ..Context::new(input.clone()) };
        ctx.use_gpu() != self.last_evaluation_used_gpu
            || Some(ctx.precision()) != self.last_evaluation_precision
    }
    pub fn execute(&mut self, input: CompositorInputData, gpu_supported: bool,
                   is_main_thread: bool, has_system_gpu_context: bool,
                   rr: &mut RenderResultStandIn, cache: &mut FrameCache,
                   effects: impl FnOnce(&mut Context, CompResult)
                       -> Option<CompResult>) {
        let mut ctx = Context::new(input);
        ctx.gpu_supported = gpu_supported;
        if ctx.use_gpu() {
            if is_main_thread || !has_system_gpu_context {
                self.gpu_context_events.push("drw_enable");
            } else {
                self.gpu_context_events.push("system_context_activate");
                self.gpu_context_events.push("gpu_render_begin");
            }
        }
        ctx.evaluate(rr, cache, effects);
        // Cache reset only after a non-canceled evaluation.
        if !ctx.is_canceled() {
            self.cache_resets += 1;
        }
        self.last_evaluation_used_gpu = ctx.use_gpu();
        self.last_evaluation_precision = Some(ctx.precision());
        self.evaluations += 1;
        if ctx.use_gpu() {
            self.gpu_context_events.push("texture_pool_reset");
            if is_main_thread || !has_system_gpu_context {
                self.gpu_context_events.push("drw_disable");
            } else {
                self.gpu_context_events.push("gpu_render_end");
                self.gpu_context_events.push("system_context_release");
            }
        }
    }
    /// Free caches under the context the last evaluation used.
    pub fn free(&mut self, is_main_thread: bool) -> Vec<&'static str> {
        let mut events = Vec::new();
        if self.last_evaluation_used_gpu {
            events.push(if is_main_thread { "drw_enable" }
                        else { "render_context_enable" });
        }
        events.push("cache_free");
        if self.last_evaluation_used_gpu {
            events.push(if is_main_thread { "drw_disable" }
                        else { "render_context_disable" });
        }
        self.last_evaluation_precision = None;
        events
    }
}

/// Render-owned slot: execute recreates on device/precision change.
#[derive(Default)]
pub struct RenderCompositorSlot {
    pub compositor: Option<Compositor>,
}
impl RenderCompositorSlot {
    pub fn execute(&mut self, input: CompositorInputData, gpu_supported: bool,
                   rr: &mut RenderResultStandIn, cache: &mut FrameCache,
                   effects: impl FnOnce(&mut Context, CompResult)
                       -> Option<CompResult>) {
        if let Some(c) = &self.compositor {
            if c.needs_to_be_recreated(&input, gpu_supported) {
                self.compositor = None;
            }
        }
        let compositor = self.compositor.get_or_insert_with(Compositor::default);
        compositor.execute(input, gpu_supported, true, false, rr, cache, effects);
    }
    pub fn free(&mut self) {
        if let Some(mut c) = self.compositor.take() {
            c.free(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> CompositorInputData {
        CompositorInputData { scene_id: 1,
            view_layers: vec!["ViewLayer".into()],
            render_data: RenderDataStandIn::default(),
            view_name: String::new(), has_render_context: true,
            needed_side_effects: SideEffectOutputTypes::VIEWER_NODE,
            triggered_by_user: false, frame_number: 1,
            view_identifier: 0, time_dependent_effects: false,
            viewer_exists: false }
    }
    fn result_with_pass() -> RenderResultStandIn {
        RenderResultStandIn { rectx: 2, recty: 1,
            layers: vec![RenderLayerStandIn { name: "ViewLayer".into(),
                passes: vec![RenderPassStandIn { name: "Combined".into(),
                    channels: 3, chan_id: "RGB".into(), view: String::new(),
                    size: [2, 1],
                    float_data: Some(vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0]),
                    gpu_texture: false }] }],
            views: vec!["".into()], ..Default::default() }
    }
    #[test]
    fn pass_types() {
        assert_eq!(pass_data_type(3, "RGB"), Some(ResultType::Float3));
        assert_eq!(pass_type(3, "RGB"), Some(ResultType::Color));
        assert_eq!(pass_type(4, "XYZW"), Some(ResultType::Float4));
        assert_eq!(pass_type(5, ""), None);
    }
    #[test]
    fn get_pass_aliases_image_and_converts() {
        let mut ctx = Context::new(input());
        let rr = result_with_pass();
        let pass = ctx.get_pass(Some(&rr), 0, "Image");
        assert!(!pass.invalid);
        assert_eq!(pass.result_type, ResultType::Color);
        assert_eq!(pass.data.len(), 8); // 2px RGBA after conversion
        assert_eq!(pass.data[3], 1.0); // alpha filled
        assert!(ctx.get_pass(Some(&rr), 0, "Nope").invalid);
        assert!(ctx.get_pass(None, 0, "Combined").invalid);
    }
    #[test]
    fn evaluate_writes_output_and_viewer() {
        let mut slot = RenderCompositorSlot::default();
        let mut rr = result_with_pass();
        let mut cache = FrameCache::default();
        slot.execute(input(), true, &mut rr, &mut cache,
                     |_ctx, combined| Some(combined));
        assert!(rr.have_combined);
        assert_eq!(rr.output[""].len(), 8);
        assert_eq!(slot.compositor.as_ref().unwrap().evaluations, 1);
        slot.free();
        assert!(slot.compositor.is_none());
    }
    #[test]
    fn precision_proxy_and_recreation() {
        let mut inp = input();
        inp.has_render_context = false;
        inp.render_data.use_preview_scale = true;
        inp.render_data.proxy_preview_scale = 50.0;
        let ctx = Context::new(inp.clone());
        assert_eq!(ctx.precision(), ResultPrecision::Half);
        assert_eq!(ctx.proxy_scale(), 0.5);
        let mut comp = Compositor::default();
        let mut rr = result_with_pass();
        let mut cache = FrameCache::default();
        comp.execute(inp.clone(), true, true, false, &mut rr, &mut cache,
                     |_c, combined| Some(combined));
        assert!(!comp.needs_to_be_recreated(&inp, true));
        inp.render_data.device = CompositorDevice::Gpu;
        assert!(comp.needs_to_be_recreated(&inp, true));
    }
    #[test]
    fn cryptomatte_metadata_and_nearest() {
        let mut rr = result_with_pass();
        rr.layers[0].passes.push(RenderPassStandIn {
            name: "CryptoObject".into(), channels: 4, chan_id: "RGBA".into(),
            view: String::new(), size: [2, 1],
            float_data: Some(vec![0.0; 8]), gpu_texture: false });
        rr.stamp.push((cryptomatte_meta_key("ViewLayer.CryptoObject", "manifest"),
                       "{}".into()));
        let mut ctx = Context::new(input());
        let pass = ctx.get_pass(Some(&rr), 0, "CryptoObject");
        assert!(pass.cryptomatte.is_cryptomatte_layer());
        assert_eq!(pass.domain.interpolation, Interpolation::Nearest);
    }
}
