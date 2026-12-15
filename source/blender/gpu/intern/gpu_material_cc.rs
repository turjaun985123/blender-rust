//! GPU materials: creation from node trees or callbacks, pass/shader
//! access, status and flags, uniform buffer, attribute/texture lists,
//! output links (surface/volume/displacement/thickness/AOV/compositor),
//! and the color-ramp / sky texture builders.
//!
//! Node-tree evaluation and backend textures are stand-ins recorded as
//! actions; ramp/sky pixel rows are built on the CPU mirror.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_material.cc";
pub const ORIGINAL_LINES: u32 = 618;
pub const STATUS: &str = "written-partial: node-tree evaluation, pass compilation and backend textures are recorded as actions";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MaterialHandle(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PassHandle(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShaderHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UniformBufHandle(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LinkHandle(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialEngine { Eevee, Compositor, Overlay }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialStatus { Queued, Compiling, Success, Failed }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptimizationStatus { NotOptimized, Optimizing, Optimized, Failed }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningType { Error, Warning, Info }
impl WarningType {
    pub fn code(self) -> i32 {
        match self { Self::Error => 0, Self::Warning => 1, Self::Info => 2 }
    }
}
#[derive(Clone, Debug)]
pub struct NodeTreeResult {
    pub material: Option<MaterialHandle>,
    pub warnings: Vec<(WarningType, String)>,
}

pub mod flags {
    pub const OBJECT_INFO: u32 = 1 << 0;
    pub const HAIR: u32 = 1 << 1;
    pub const VOLUME: u32 = 1 << 2;
    pub const SHADOW: u32 = 1 << 3;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    CreateFromNodeTree { engine: MaterialEngine },
    CreateFromCallbacks { engine: MaterialEngine },
    FreeSingle(MaterialHandle),
    ReleasePass(PassHandle),
    FreeUniformBuf(UniformBufHandle),
    FreeTexture(TextureHandle),
    CreateUniformBuffer { inputs: usize },
    BuildRampTexture { rows: usize, size: usize },
    BuildSkyTexture { layers: usize, width: usize, height: usize },
    LinkFunction { name: String },
}

#[derive(Debug, Default)]
pub struct ColorBandBuilder {
    pub rows: Vec<Vec<[f32; 4]>>,
}
impl ColorBandBuilder {
    pub fn add_row(&mut self, pixels: &[[f32; 4]]) -> usize {
        self.rows.push(pixels.to_vec());
        self.rows.len() - 1
    }
    pub fn sample(&self, row: usize, t: f32) -> Option<[f32; 4]> {
        let pixels = self.rows.get(row)?;
        if pixels.is_empty() { return None; }
        let pos = t.clamp(0.0, 1.0) * (pixels.len() - 1) as f32;
        let lo = pos.floor() as usize;
        let hi = (lo + 1).min(pixels.len() - 1);
        let frac = pos - lo as f32;
        let mut out = [0.0; 4];
        for i in 0..4 { out[i] = pixels[lo][i] + (pixels[hi][i] - pixels[lo][i]) * frac; }
        Some(out)
    }
}
#[derive(Debug, Default)]
pub struct SkyBuilder {
    pub layers: Vec<(usize, usize, Vec<[f32; 4]>)>, // width, height, pixels
}
impl SkyBuilder {
    pub fn add_layer(&mut self, width: usize, height: usize, pixels: &[[f32; 4]]) -> usize {
        self.layers.push((width, height, pixels.to_vec()));
        self.layers.len() - 1
    }
}

#[derive(Debug)]
pub struct GpuMaterial {
    pub handle: MaterialHandle,
    pub engine: MaterialEngine,
    pub name: String,
    pub uuid: u64,
    pub pass: Option<PassHandle>,
    pub optimized_pass: Option<PassHandle>,
    pub shader: Option<ShaderHandle>,
    pub status: MaterialStatus,
    pub optimization: OptimizationStatus,
    pub compilation_timestamp: u64,
    pub flags: u32,
    pub ubo: Option<UniformBufHandle>,
    pub attributes: Vec<String>,
    pub textures: Vec<String>,
    pub uniform_attributes: Vec<String>,
    pub layer_attributes: Vec<String>,
    pub has_surface: bool,
    pub has_volume: bool,
    pub has_displacement: bool,
    pub has_thickness: bool,
    pub aov_links: Vec<(i32, LinkHandle)>,
    pub compositor_links: Vec<LinkHandle>,
    pub coba: ColorBandBuilder,
    pub sky: SkyBuilder,
    pub coba_tex: Option<TextureHandle>,
    pub sky_tex: Option<TextureHandle>,
}
impl GpuMaterial {
    fn new(handle: MaterialHandle, engine: MaterialEngine, name: &str) -> Self {
        Self { handle, engine, name: name.into(), uuid: handle.0,
            pass: None, optimized_pass: None, shader: None,
            status: MaterialStatus::Queued, optimization: OptimizationStatus::NotOptimized,
            compilation_timestamp: 0, flags: 0, ubo: None,
            attributes: Vec::new(), textures: Vec::new(),
            uniform_attributes: Vec::new(), layer_attributes: Vec::new(),
            has_surface: false, has_volume: false, has_displacement: false,
            has_thickness: false, aov_links: Vec::new(), compositor_links: Vec::new(),
            coba: ColorBandBuilder::default(), sky: SkyBuilder::default(),
            coba_tex: None, sky_tex: None }
    }
}

#[derive(Debug, Default)]
pub struct MaterialManager {
    materials: HashMap<MaterialHandle, GpuMaterial>,
    next: u64,
    pub actions: Vec<Action>,
}
impl MaterialManager {
    pub fn new() -> Self { Self { next: 1, ..Default::default() } }
    fn create(&mut self, engine: MaterialEngine, name: &str) -> MaterialHandle {
        let handle = MaterialHandle(self.next);
        self.next += 1;
        self.materials.insert(handle, GpuMaterial::new(handle, engine, name));
        handle
    }
    pub fn from_nodetree(&mut self, engine: MaterialEngine, name: &str,
                         has_surface: bool, has_volume: bool,
                         warnings: Vec<(WarningType, String)>) -> NodeTreeResult {
        let handle = self.create(engine, name);
        if let Some(material) = self.materials.get_mut(&handle) {
            material.has_surface = has_surface;
            material.has_volume = has_volume;
            material.pass = Some(PassHandle(handle.0));
            if warnings.iter().any(|(kind, _)| *kind == WarningType::Error) {
                material.status = MaterialStatus::Failed;
            }
        }
        self.actions.push(Action::CreateFromNodeTree { engine });
        NodeTreeResult { material: Some(handle), warnings }
    }
    pub fn from_callbacks(&mut self, engine: MaterialEngine, name: &str) -> MaterialHandle {
        let handle = self.create(engine, name);
        if let Some(material) = self.materials.get_mut(&handle) {
            material.pass = Some(PassHandle(handle.0));
            material.has_surface = true;
        }
        self.actions.push(Action::CreateFromCallbacks { engine });
        handle
    }
    pub fn free_single(&mut self, handle: MaterialHandle) {
        if let Some(material) = self.materials.remove(&handle) {
            if let Some(pass) = material.optimized_pass {
                self.actions.push(Action::ReleasePass(pass));
            }
            if let Some(pass) = material.pass {
                self.actions.push(Action::ReleasePass(pass));
            }
            if let Some(ubo) = material.ubo {
                self.actions.push(Action::FreeUniformBuf(ubo));
            }
            if let Some(tex) = material.coba_tex {
                self.actions.push(Action::FreeTexture(tex));
            }
            if let Some(tex) = material.sky_tex {
                self.actions.push(Action::FreeTexture(tex));
            }
            self.actions.push(Action::FreeSingle(handle));
        }
    }
    pub fn free_list(&mut self, handles: &[MaterialHandle]) {
        for handle in handles { self.free_single(*handle); }
    }
    pub fn free_all(&mut self) {
        let handles: Vec<MaterialHandle> = self.materials.keys().copied().collect();
        self.free_list(&handles);
    }
    pub fn get(&self, handle: MaterialHandle) -> Option<&GpuMaterial> {
        self.materials.get(&handle)
    }
    pub fn get_mut(&mut self, handle: MaterialHandle) -> Option<&mut GpuMaterial> {
        self.materials.get_mut(&handle)
    }
    pub fn name(&self, handle: MaterialHandle) -> Option<&str> {
        self.get(handle).map(|m| m.name.as_str())
    }
    pub fn uuid(&self, handle: MaterialHandle) -> u64 {
        self.get(handle).map(|m| m.uuid).unwrap_or(0)
    }
    pub fn pass(&self, handle: MaterialHandle) -> Option<PassHandle> {
        self.get(handle).and_then(|m| m.optimized_pass.or(m.pass))
    }
    pub fn shader(&self, handle: MaterialHandle) -> Option<ShaderHandle> {
        self.get(handle).and_then(|m| m.shader)
    }
    pub fn status(&self, handle: MaterialHandle) -> Option<MaterialStatus> {
        self.get(handle).map(|m| m.status)
    }
    pub fn optimization_status(&self, handle: MaterialHandle) -> Option<OptimizationStatus> {
        self.get(handle).map(|m| m.optimization)
    }
    pub fn compilation_timestamp(&self, handle: MaterialHandle) -> u64 {
        self.get(handle).map(|m| m.compilation_timestamp).unwrap_or(0)
    }
    pub fn flag_get(&self, handle: MaterialHandle, flag: u32) -> bool {
        self.get(handle).map(|m| m.flags & flag != 0).unwrap_or(false)
    }
    pub fn flag(&self, handle: MaterialHandle) -> u32 {
        self.get(handle).map(|m| m.flags).unwrap_or(0)
    }
    pub fn flag_set(&mut self, handle: MaterialHandle, flag: u32) {
        if let Some(material) = self.get_mut(handle) { material.flags |= flag; }
    }
    pub fn uniform_buffer_create(&mut self, handle: MaterialHandle, inputs: usize) {
        if let Some(material) = self.get_mut(handle) {
            material.ubo = Some(UniformBufHandle(handle.0 as u32));
        }
        self.actions.push(Action::CreateUniformBuffer { inputs });
    }
    pub fn uniform_buffer_get(&self, handle: MaterialHandle) -> Option<UniformBufHandle> {
        self.get(handle).and_then(|m| m.ubo)
    }
    pub fn output_surface(&mut self, handle: MaterialHandle, _link: LinkHandle) {
        if let Some(m) = self.get_mut(handle) { m.has_surface = true; }
    }
    pub fn output_volume(&mut self, handle: MaterialHandle, _link: LinkHandle) {
        if let Some(m) = self.get_mut(handle) { m.has_volume = true; }
    }
    pub fn output_displacement(&mut self, handle: MaterialHandle, _link: LinkHandle) {
        if let Some(m) = self.get_mut(handle) { m.has_displacement = true; }
    }
    pub fn output_thickness(&mut self, handle: MaterialHandle, _link: LinkHandle) {
        if let Some(m) = self.get_mut(handle) { m.has_thickness = true; }
    }
    pub fn add_output_link_aov(&mut self, handle: MaterialHandle, link: LinkHandle,
                               hash: i32) {
        if let Some(m) = self.get_mut(handle) { m.aov_links.push((hash, link)); }
    }
    pub fn add_output_link_composite(&mut self, handle: MaterialHandle, link: LinkHandle) {
        if let Some(m) = self.get_mut(handle) { m.compositor_links.push(link); }
    }
    pub fn ramp_texture_row_set(&mut self, handle: MaterialHandle,
                                pixels: &[[f32; 4]]) -> Option<usize> {
        let row = self.get_mut(handle)?.coba.add_row(pixels);
        Some(row)
    }
    pub fn sky_texture_layer_set(&mut self, handle: MaterialHandle, width: usize,
                                 height: usize, pixels: &[[f32; 4]]) -> Option<usize> {
        let layer = self.get_mut(handle)?.sky.add_layer(width, height, pixels);
        Some(layer)
    }
    pub fn ramp_texture_build(&mut self, handle: MaterialHandle, tex: TextureHandle) {
        if let Some(material) = self.get_mut(handle) {
            let rows = material.coba.rows.len();
            let size = material.coba.rows.first().map(|r| r.len()).unwrap_or(0);
            if rows > 0 {
                material.coba_tex = Some(tex);
                self.actions.push(Action::BuildRampTexture { rows, size });
            }
        }
    }
    pub fn sky_texture_build(&mut self, handle: MaterialHandle, tex: TextureHandle) {
        if let Some(material) = self.get_mut(handle) {
            if let Some((width, height, _)) = material.sky.layers.first().cloned() {
                let layers = material.sky.layers.len();
                material.sky_tex = Some(tex);
                self.actions.push(Action::BuildSkyTexture { layers, width, height });
            }
        }
    }
    /// Constant-setter link helpers (set_value / set_rgb / set_rgba).
    pub fn link_constant(&mut self, handle: MaterialHandle, components: usize)
                         -> Option<LinkHandle> {
        self.get(handle)?;
        let name = match components {
            1 => "set_value", 3 => "set_rgb", _ => "set_rgba",
        };
        self.actions.push(Action::LinkFunction { name: name.into() });
        Some(LinkHandle(handle.0 * 10 + components as u64))
    }
    pub fn split_sub_function(&self, handle: MaterialHandle, name: &str) -> Option<String> {
        self.get(handle)?;
        Some(format!("{name}_sub_{}", handle.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle_flags_and_outputs() {
        let mut mgr = MaterialManager::new();
        let result = mgr.from_nodetree(MaterialEngine::Eevee, "mat", true, false,
            vec![(WarningType::Warning, "heads up".into())]);
        let handle = result.material.unwrap();
        assert_eq!(mgr.status(handle), Some(MaterialStatus::Queued));
        mgr.flag_set(handle, flags::OBJECT_INFO);
        assert!(mgr.flag_get(handle, flags::OBJECT_INFO));
        mgr.output_volume(handle, LinkHandle(1));
        assert!(mgr.get(handle).unwrap().has_volume);
        mgr.uniform_buffer_create(handle, 3);
        assert!(mgr.uniform_buffer_get(handle).is_some());
        mgr.free_single(handle);
        assert!(mgr.get(handle).is_none());
    }
    #[test]
    fn ramp_sampling() {
        let mut builder = ColorBandBuilder::default();
        builder.add_row(&[[0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]]);
        assert_eq!(builder.sample(0, 0.5).unwrap()[0], 0.5);
    }
}
