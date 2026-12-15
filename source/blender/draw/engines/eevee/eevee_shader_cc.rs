//! Eevee shader module implementation: slot allocation, create-info amendment, material/world program requests.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_shader.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1945;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: node-tree codegen, GPU material compilation and pass replacement callbacks are modelled as descriptors; no real shader is compiled";

/// Material pipeline flavour a generated program will serve. Each
/// flavour gets different defines, bindings and fragment outputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaterialPipeline {
    Deferred, Forward, Shadow, Prepass, PrepassPlanar,
    VolumeMaterial, VolumeOccupancy, Capture, Probe,
}
impl MaterialPipeline {
    pub fn is_prepass(self) -> bool {
        matches!(self, Self::Prepass | Self::PrepassPlanar | Self::Shadow)
    }
    pub fn is_volume(self) -> bool {
        matches!(self, Self::VolumeMaterial | Self::VolumeOccupancy)
    }
    pub fn writes_color(self) -> bool { !self.is_prepass() }
}

/// Geometry flavour feeding the vertex stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaterialGeometry { Mesh, Curves, PointCloud, Volume, World, GreasePencil }

/// Features detected on a material that change code generation.
/// Collected once so every pipeline amendment reads the same facts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaterialFeatures {
    pub has_transparency: bool,
    pub has_displacement: bool,
    pub has_raytraced_transmission: bool,
    pub has_raycast: bool,
    pub uses_ao_node: bool,
    pub uses_barycentric: bool,
    pub uses_attributes: bool,
    pub is_shadow_caster_only: bool,
}
impl MaterialFeatures {
    /// A plain opaque material can reuse the default shadow program
    /// instead of compiling a bespoke one.
    pub fn can_use_default_shadow(&self) -> bool {
        !self.has_transparency && !self.has_displacement && !self.uses_attributes
    }
    pub fn needs_forward(&self) -> bool {
        self.has_transparency || self.has_raytraced_transmission
    }
}

/// One binding slot assignment in a create-info description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingDesc {
    pub name: String,
    pub slot: i32,
    pub kind: BindingKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingKind { Sampler, Image, UniformBuffer, StorageBuffer, VertexInput }

/// Mutable create-info stand-in: defines, bindings, fragment outputs.
/// Amendment functions append to it; the backend turns it into a
/// real program description.
#[derive(Clone, Debug, Default)]
pub struct CreateInfo {
    pub name: String,
    pub defines: Vec<(String, String)>,
    pub bindings: Vec<BindingDesc>,
    pub fragment_outputs: Vec<String>,
    pub dependencies: Vec<String>,
}
impl CreateInfo {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }
    pub fn define(&mut self, name: &str, value: impl Into<String>) {
        if let Some(d) = self.defines.iter_mut().find(|(n, _)| n == name) {
            d.1 = value.into();
        } else {
            self.defines.push((name.to_string(), value.into()));
        }
    }
    pub fn define_bool(&mut self, name: &str, value: bool) {
        self.define(name, if value { "true" } else { "false" });
    }
    pub fn has_define(&self, name: &str) -> bool {
        self.defines.iter().any(|(n, _)| n == name)
    }
    pub fn bind(&mut self, name: &str, slot: i32, kind: BindingKind) {
        self.bindings.retain(|b| b.name != name);
        self.bindings.push(BindingDesc { name: name.to_string(), slot, kind });
    }
    pub fn dependency(&mut self, name: &str) {
        if !self.dependencies.iter().any(|d| d == name) {
            self.dependencies.push(name.to_string());
        }
    }
}

/// Hands out sampler and vertex-input slots while walking a tree of
/// create-infos. Slots are a scarce, fixed-size resource: the
/// allocator tracks which are taken and reports overflow instead of
/// silently aliasing two textures onto one slot.
#[derive(Debug)]
pub struct SlotAllocator {
    available_samplers: u32,
    available_vertex_inputs: u32,
    visited: Vec<String>,
    pub max_samplers: u32,
}
impl Default for SlotAllocator {
    fn default() -> Self {
        Self { available_samplers: u32::MAX, available_vertex_inputs: u32::MAX,
               visited: Vec::new(), max_samplers: 32 }
    }
}
impl SlotAllocator {
    pub fn new(max_samplers: u32) -> Self {
        Self { max_samplers, ..Self::default() }
    }
    pub fn reserve_sampler_slot(&mut self, slot: i32) {
        if (0..32).contains(&slot) {
            self.available_samplers &= !(1u32 << slot);
        }
    }
    pub fn set_vertex_input(&mut self, index: i32) {
        if (0..32).contains(&index) {
            self.available_vertex_inputs &= !(1u32 << index);
        }
    }
    pub fn sampler_overflow(&self) -> bool {
        self.requested_sampler_count() > self.max_samplers as i32
    }
    pub fn requested_sampler_count(&self) -> i32 {
        (32 - self.available_samplers.count_ones()) as i32
    }
    pub fn vertex_id_overflow(&self) -> bool {
        self.available_vertex_inputs.count_ones() < 16
    }
    /// Lowest free sampler slot, or -1 when the budget is exhausted.
    pub fn get_next_sampler(&mut self) -> i32 {
        if self.available_samplers == 0 { return -1; }
        let slot = self.available_samplers.trailing_zeros() as i32;
        self.reserve_sampler_slot(slot);
        slot
    }
    /// Walk an info and its dependencies once each, reserving the
    /// slots they already claim so generated code cannot reuse them.
    pub fn reserve_slots(&mut self, info: &CreateInfo, library: &[CreateInfo]) {
        if self.visited.iter().any(|n| n == &info.name) { return; }
        self.visited.push(info.name.clone());
        for b in &info.bindings {
            match b.kind {
                BindingKind::Sampler | BindingKind::Image => self.reserve_sampler_slot(b.slot),
                BindingKind::VertexInput => self.set_vertex_input(b.slot),
                _ => {}
            }
        }
        for dep in &info.dependencies {
            if let Some(d) = library.iter().find(|i| &i.name == dep) {
                let d = d.clone();
                self.reserve_slots(&d, library);
            }
        }
    }
    pub fn visited_count(&self) -> usize { self.visited.len() }
}

/// Everything the codegen callback needs to know about one request,
/// bundled so the callback signature stays stable as features grow.
#[derive(Clone, Debug)]
pub struct CallbackThunk {
    pub pipeline: MaterialPipeline,
    pub geometry: MaterialGeometry,
    pub features: MaterialFeatures,
    pub use_clip_plane: bool,
    pub errors: Vec<String>,
}
impl CallbackThunk {
    pub fn is_prepass(&self) -> bool { self.pipeline.is_prepass() }
    pub fn store_error(&mut self, message: String) { self.errors.push(message); }
}

/// Amend a material create-info for one pipeline: set the pipeline
/// defines, attach the shared uniform/texture bindings, and declare
/// the fragment outputs that pipeline is allowed to write.
pub fn material_create_info_amend(info: &mut CreateInfo, thunk: &CallbackThunk) {
    let f = &thunk.features;
    info.define_bool("is_volume_pipe", thunk.pipeline == MaterialPipeline::VolumeMaterial);
    info.define_bool("is_occupancy_pipe", thunk.pipeline == MaterialPipeline::VolumeOccupancy);
    info.define_bool("use_clip_plane", thunk.use_clip_plane
        || thunk.pipeline == MaterialPipeline::PrepassPlanar);
    info.define_bool("use_ao_node", f.uses_ao_node && !thunk.is_prepass());
    info.define_bool("use_barycentric", f.uses_barycentric);
    info.define_bool("has_transparency", f.has_transparency);
    info.define_bool("has_displacement", f.has_displacement);
    info.dependency("eevee_uniforms");
    info.dependency("eevee_attributes_lib");
    info.bind("uniform_buf", 0, BindingKind::UniformBuffer);
    if thunk.pipeline.writes_color() {
        info.fragment_outputs.push("out_color".to_string());
    }
    if thunk.pipeline == MaterialPipeline::Deferred {
        info.fragment_outputs.push("out_gbuffer".to_string());
        info.dependency("eevee_gbuffer_write_lib");
    }
    if thunk.pipeline.is_volume() {
        info.dependency("eevee_volume_lib");
    }
}

/// Produce the amended create-info for every pipeline a material
/// participates in, skipping pipelines its features rule out.
pub fn material_create_info_pipelines_amend(
    base: &CreateInfo,
    geometry: MaterialGeometry,
    features: MaterialFeatures,
) -> Vec<(MaterialPipeline, CreateInfo)> {
    let mut pipelines = vec![MaterialPipeline::Deferred, MaterialPipeline::Shadow,
                             MaterialPipeline::Prepass];
    if features.needs_forward() { pipelines.push(MaterialPipeline::Forward); }
    if geometry == MaterialGeometry::Volume {
        pipelines.push(MaterialPipeline::VolumeMaterial);
        pipelines.push(MaterialPipeline::VolumeOccupancy);
    }
    pipelines.into_iter().map(|p| {
        let thunk = CallbackThunk { pipeline: p, geometry, features,
                                    use_clip_plane: false, errors: Vec::new() };
        let mut info = base.clone();
        info.name = format!("{}_{:?}", base.name, p).to_lowercase();
        material_create_info_amend(&mut info, &thunk);
        (p, info)
    }).collect()
}

/// Result of asking for a material or world program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShaderRequest {
    Ready(String),
    Compiling(String),
    Failed(Vec<String>),
    /// Caller may substitute the shared default program.
    UseDefault,
}

/// Decide, without compiling anything, what a material request maps
/// to: default shadow program, an existing variant, or a new compile.
pub fn material_shader_get(
    material_name: &str,
    pipeline: MaterialPipeline,
    features: MaterialFeatures,
    already_compiled: &[String],
) -> ShaderRequest {
    if pipeline == MaterialPipeline::Shadow && features.can_use_default_shadow() {
        return ShaderRequest::UseDefault;
    }
    let name = format!("{material_name}_{pipeline:?}").to_lowercase();
    if already_compiled.iter().any(|n| n == &name) {
        ShaderRequest::Ready(name)
    } else {
        ShaderRequest::Compiling(name)
    }
}

pub fn world_shader_get(has_volume: bool, already_compiled: bool) -> ShaderRequest {
    let name = if has_volume { "world_volume" } else { "world_surface" }.to_string();
    if already_compiled { ShaderRequest::Ready(name) } else { ShaderRequest::Compiling(name) }
}

/// Name under which a static program's create-info is registered.
pub fn static_shader_create_info_name_get(short_name: &str) -> String {
    if short_name.starts_with("eevee_") { short_name.to_string() }
    else { format!("eevee_{short_name}") }
}

/// Collect node-tree errors into a single report string, de-duplicated
/// and in first-seen order, for display in the material panel.
pub fn store_node_tree_errors(errors: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in errors {
        if !e.is_empty() && !out.contains(e) { out.push(e.clone()); }
    }
    out
}

/// Pass-replacement decision: when a bespoke program is not ready,
/// which already-available program stands in for this pass?
pub fn pass_replacement_cb(pipeline: MaterialPipeline, features: MaterialFeatures) -> &'static str {
    match pipeline {
        MaterialPipeline::Shadow if features.can_use_default_shadow() => "eevee_shadow_default",
        MaterialPipeline::Prepass | MaterialPipeline::PrepassPlanar => "eevee_prepass_default",
        MaterialPipeline::VolumeOccupancy => "eevee_volume_occupancy_default",
        _ => "eevee_error_material",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocator_hands_out_lowest_slots() {
        let mut a = SlotAllocator::new(4);
        a.reserve_sampler_slot(0);
        assert_eq!(a.get_next_sampler(), 1);
        assert_eq!(a.requested_sampler_count(), 2);
        assert!(!a.sampler_overflow());
    }
    #[test]
    fn allocator_walks_dependencies_once() {
        let mut lib = CreateInfo::new("lib");
        lib.bind("tex", 3, BindingKind::Sampler);
        let mut main = CreateInfo::new("main");
        main.dependency("lib");
        main.dependency("lib");
        let mut a = SlotAllocator::default();
        a.reserve_slots(&main, &[lib]);
        assert_eq!(a.visited_count(), 2);
        assert_eq!(a.requested_sampler_count(), 1);
    }
    #[test]
    fn amend_sets_pipeline_defines() {
        let thunk = CallbackThunk { pipeline: MaterialPipeline::Deferred,
            geometry: MaterialGeometry::Mesh, features: MaterialFeatures::default(),
            use_clip_plane: false, errors: Vec::new() };
        let mut info = CreateInfo::new("mat");
        material_create_info_amend(&mut info, &thunk);
        assert!(info.has_define("is_volume_pipe"));
        assert!(info.fragment_outputs.iter().any(|o| o == "out_gbuffer"));
    }
    #[test]
    fn plain_material_uses_default_shadow() {
        let f = MaterialFeatures::default();
        assert_eq!(material_shader_get("m", MaterialPipeline::Shadow, f, &[]),
                   ShaderRequest::UseDefault);
        assert_eq!(pass_replacement_cb(MaterialPipeline::Shadow, f), "eevee_shadow_default");
    }
    #[test]
    fn errors_are_deduplicated() {
        let e = vec!["a".to_string(), "a".to_string(), String::new(), "b".to_string()];
        assert_eq!(store_node_tree_errors(&e).len(), 2);
    }
}
