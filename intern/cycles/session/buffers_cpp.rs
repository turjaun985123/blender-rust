//! Rust equivalent of upstream `intern/cycles/session/buffers.cpp`.
//! Pass offset/stride computation, display-pass substitution, and copying
//! denoised passes between buffers with different pass layouts.
pub const ORIGINAL_PATH: &str = "intern/cycles/session/buffers.cpp";
pub const ORIGINAL_LINES: u32 = 374;
pub const STATUS: &str = "written-partial: Node socket registration omitted; Pass::get_info table approximated; device copy is host-side";

pub const PASS_UNUSED: i32 = -1; // upstream ~0
pub const PASS_NUM: usize = 129;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PassType {
    None = 0, Combined = 1, Emission, Background, Ao, Diffuse, DiffuseDirect,
    DiffuseIndirect, Glossy, GlossyDirect, GlossyIndirect, Transmission,
    TransmissionDirect, TransmissionIndirect, Volume, VolumeDirect, VolumeIndirect,
    VolumeScatter, VolumeTransmit,
    Depth = 32, Position, Normal, Roughness, Uv, ObjectId, MaterialId, Motion,
    MotionWeight, Cryptomatte, AovColor, AovValue, AdaptiveAuxBuffer, SampleCount,
    DiffuseColor, GlossyColor, TransmissionColor, Mist, RenderTime,
    ShadowCatcher, ShadowCatcherSampleCount, ShadowCatcherMatte,
    GuidingColor, GuidingProbability, GuidingAvgRoughness, VolumeMajorant,
    VolumeMajorantSampleCount,
    DenoisingAlbedo = 64, DenoisingSpecularAlbedo, DenoisingNormal, DenoisingRoughness,
    DenoisingDepth, DenoisingBackwardMotion, DenoisingSpecularMotion,
    BakePrimitive = 96, BakeSeed, BakeDifferential, DenoisingPrevious = 128,
}
impl PassType { pub fn from_i32(v: i32) -> Option<Self> {
    use PassType::*;
    Some(match v { 0=>None,1=>Combined,2=>Emission,3=>Background,4=>Ao,5=>Diffuse,
      6=>DiffuseDirect,7=>DiffuseIndirect,8=>Glossy,9=>GlossyDirect,10=>GlossyIndirect,
      11=>Transmission,12=>TransmissionDirect,13=>TransmissionIndirect,14=>Volume,
      15=>VolumeDirect,16=>VolumeIndirect,17=>VolumeScatter,18=>VolumeTransmit,
      32=>Depth,33=>Position,34=>Normal,35=>Roughness,36=>Uv,37=>ObjectId,38=>MaterialId,
      39=>Motion,40=>MotionWeight,41=>Cryptomatte,42=>AovColor,43=>AovValue,
      44=>AdaptiveAuxBuffer,45=>SampleCount,46=>DiffuseColor,47=>GlossyColor,
      48=>TransmissionColor,49=>Mist,50=>RenderTime,51=>ShadowCatcher,
      52=>ShadowCatcherSampleCount,53=>ShadowCatcherMatte,54=>GuidingColor,
      55=>GuidingProbability,56=>GuidingAvgRoughness,57=>VolumeMajorant,
      58=>VolumeMajorantSampleCount,64=>DenoisingAlbedo,65=>DenoisingSpecularAlbedo,
      66=>DenoisingNormal,67=>DenoisingRoughness,68=>DenoisingDepth,
      69=>DenoisingBackwardMotion,70=>DenoisingSpecularMotion,96=>BakePrimitive,
      97=>BakeSeed,98=>BakeDifferential,128=>DenoisingPrevious,_=>return None })
} }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum PassMode { #[default] Noisy, Denoised }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassInfo { pub num_components: i32, pub is_written: bool }
/// Component counts mirroring scene/pass.cpp categories (stand-in table).
pub fn pass_info(t: PassType, mode: PassMode, _albedo: bool, lightgroup: bool) -> PassInfo {
    use PassType::*;
    let n = match t {
        None => 0,
        Combined | ShadowCatcher | ShadowCatcherMatte | Cryptomatte | AovColor => if lightgroup { 3 } else { 4 },
        Depth | Roughness | ObjectId | MaterialId | MotionWeight | AovValue | SampleCount
        | Mist | RenderTime | ShadowCatcherSampleCount | DenoisingRoughness | DenoisingDepth
        | BakeSeed | VolumeMajorantSampleCount => 1,
        Uv | Motion | DenoisingBackwardMotion | DenoisingSpecularMotion => 3,
        _ => 3,
    };
    let _ = mode;
    PassInfo { num_components: n, is_written: n > 0 }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BufferPass {
    pub pass_type: PassType, pub mode: PassMode, pub name: String,
    pub include_albedo: bool, pub lightgroup: String, pub offset: i32,
}
impl Default for BufferPass {
    fn default() -> Self { Self { pass_type: PassType::None, mode: PassMode::Noisy,
        name: String::new(), include_albedo: false, lightgroup: String::new(), offset: -1 } }
}
impl BufferPass {
    pub fn new(pass_type: PassType, mode: PassMode, name: &str) -> Self {
        Self { pass_type, mode, name: name.into(), ..Default::default() }
    }
    pub fn get_info(&self) -> PassInfo {
        pass_info(self.pass_type, self.mode, self.include_albedo, !self.lightgroup.is_empty())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct BufferParams {
    pub width: i32, pub height: i32,
    pub window_x: i32, pub window_y: i32, pub window_width: i32, pub window_height: i32,
    pub full_x: i32, pub full_y: i32, pub full_width: i32, pub full_height: i32,
    pub offset: i32, pub stride: i32, pub pass_stride: i32,
    pub passes: Vec<BufferPass>, pub layer: String, pub view: String,
    pub samples: i32, pub exposure: f32,
    pub use_approximate_shadow_catcher: bool, pub use_transparent_background: bool,
    pass_offset: [i32; PASS_NUM * 2],
}
impl Default for BufferParams {
    fn default() -> Self { Self { width:0,height:0,window_x:0,window_y:0,window_width:0,
        window_height:0,full_x:0,full_y:0,full_width:0,full_height:0,offset:-1,stride:-1,
        pass_stride:-1,passes:Vec::new(),layer:String::new(),view:String::new(),samples:0,
        exposure:1.0,use_approximate_shadow_catcher:false,use_transparent_background:false,
        pass_offset:[PASS_UNUSED; PASS_NUM*2] } }
}
pub fn pass_type_mode_to_index(t: PassType, mode: PassMode) -> usize {
    t as usize * 2 + if mode == PassMode::Denoised { 1 } else { 0 }
}
impl BufferParams {
    pub fn new() -> Self { Self::default() }
    pub fn reset_pass_offset(&mut self) { self.pass_offset = [PASS_UNUSED; PASS_NUM * 2]; }
    pub fn update_offset_stride(&mut self) {
        self.offset = -(self.full_x + self.full_y * self.width);
        self.stride = self.width;
    }
    pub fn update_passes(&mut self) {
        self.update_offset_stride(); self.reset_pass_offset();
        self.pass_stride = 0;
        for pass in &self.passes {
            if pass.offset != PASS_UNUSED {
                let idx = pass_type_mode_to_index(pass.pass_type, pass.mode);
                if self.pass_offset[idx] == PASS_UNUSED { self.pass_offset[idx] = self.pass_stride; }
                self.pass_stride += pass.get_info().num_components;
            }
        }
    }
    /// Build buffer passes from scene passes `(type, mode, name, written)`.
    pub fn update_passes_from_scene(&mut self, scene: &[(PassType, PassMode, String, bool)]) {
        self.passes.clear(); self.pass_stride = 0;
        for (t, mode, name, written) in scene {
            let mut p = BufferPass::new(*t, *mode, name);
            if *written { p.offset = self.pass_stride;
                self.pass_stride += p.get_info().num_components; }
            else { p.offset = PASS_UNUSED; }
            self.passes.push(p);
        }
        self.update_passes();
    }
    pub fn get_pass_offset(&self, t: PassType, mode: PassMode) -> i32 {
        if t == PassType::None { return PASS_UNUSED; }
        self.pass_offset[pass_type_mode_to_index(t, mode)]
    }
    pub fn find_pass_by_name(&self, name: &str) -> Option<&BufferPass> {
        self.passes.iter().find(|p| p.name == name)
    }
    pub fn find_pass(&self, t: PassType, mode: PassMode) -> Option<&BufferPass> {
        self.passes.iter().find(|p| p.pass_type == t && p.mode == mode)
    }
    pub fn get_actual_display_pass(&self, t: PassType, mode: PassMode) -> Option<&BufferPass> {
        let pass = self.find_pass(t, mode)?;
        if pass.pass_type == PassType::Combined && pass.lightgroup.is_empty() {
            if let Some(m) = self.find_pass(PassType::ShadowCatcherMatte, pass.mode) { return Some(m); }
        }
        Some(pass)
    }
    pub fn modified(&self, o: &BufferParams) -> bool {
        self.width != o.width || self.height != o.height
        || self.full_x != o.full_x || self.full_y != o.full_y
        || self.full_width != o.full_width || self.full_height != o.full_height
        || self.window_x != o.window_x || self.window_y != o.window_y
        || self.window_width != o.window_width || self.window_height != o.window_height
        || self.offset != o.offset || self.stride != o.stride || self.pass_stride != o.pass_stride
        || self.layer != o.layer || self.view != o.view || self.exposure != o.exposure
        || self.use_approximate_shadow_catcher != o.use_approximate_shadow_catcher
        || self.use_transparent_background != o.use_transparent_background
        || self.passes != o.passes
    }
}
#[derive(Debug, Default)]
pub struct RenderBuffers { pub params: BufferParams, pub buffer: Vec<f32>, pub on_device: bool }
impl RenderBuffers {
    pub fn new() -> Self { Self::default() }
    pub fn reset(&mut self, params: BufferParams) {
        assert!(params.pass_stride != -1);
        self.buffer = vec![0.0; (params.width * params.pass_stride * params.height).max(0) as usize];
        self.params = params; self.on_device = true;
    }
    pub fn zero(&mut self) { self.buffer.fill(0.0); }
    pub fn copy_from_device(&mut self) -> bool { self.on_device }
    pub fn copy_to_device(&mut self) { self.on_device = true; }
}

/// Copy every denoised pass present in both buffers, pixel by pixel.
pub fn render_buffers_host_copy_denoised(
    dst: &mut RenderBuffers, dst_params: &BufferParams,
    src: &RenderBuffers, src_params: &BufferParams, src_offset: usize)
{
    assert_eq!(dst_params.width, src_params.width);
    let mut offsets = Vec::new();
    for i in 0..PASS_NUM as i32 {
        let Some(t) = PassType::from_i32(i) else { continue };
        let d = dst_params.get_pass_offset(t, PassMode::Denoised);
        let s = src_params.get_pass_offset(t, PassMode::Denoised);
        if d == PASS_UNUSED || s == PASS_UNUSED { continue; }
        offsets.push((d as usize, s as usize,
            pass_info(t, PassMode::Denoised, false, false).num_components as usize));
    }
    let (dstride, sstride) = (dst_params.pass_stride as usize, src_params.pass_stride as usize);
    let pixels = (dst_params.width * dst_params.height).max(0) as usize;
    for px in 0..pixels {
        for &(d, s, n) in &offsets {
            for c in 0..n {
                dst.buffer[px * dstride + d + c] =
                    src.buffer[(src_offset + px) * sstride + s + c];
            }
        }
    }
}
#[cfg(test)]
mod tests { use super::*;
    fn params(passes: &[(PassType, PassMode, String, bool)]) -> BufferParams {
        let mut p = BufferParams { width: 2, height: 1, ..Default::default() };
        p.update_passes_from_scene(passes); p
    }
    #[test] fn copy_denoised_relayouts() {
        let sp = params(&[(PassType::Combined, PassMode::Denoised, "C".into(), true),
                          (PassType::Depth, PassMode::Denoised, "D".into(), true)]);
        let dp = params(&[(PassType::Depth, PassMode::Denoised, "D".into(), true),
                          (PassType::Combined, PassMode::Denoised, "C".into(), true)]);
        let mut src = RenderBuffers::new(); src.reset(sp.clone());
        src.buffer = vec![1.,2.,3.,4.,9., 5.,6.,7.,8.,10.];
        let mut dst = RenderBuffers::new(); dst.reset(dp.clone());
        render_buffers_host_copy_denoised(&mut dst, &dp, &src, &sp, 0);
        assert_eq!(dst.buffer, vec![9.,1.,2.,3.,4., 10.,5.,6.,7.,8.]);
    }
    #[test] fn shadow_catcher_display_substitution() {
        let p = params(&[(PassType::Combined, PassMode::Noisy, "C".into(), true),
                         (PassType::ShadowCatcherMatte, PassMode::Noisy, "M".into(), true)]);
        assert_eq!(p.get_actual_display_pass(PassType::Combined, PassMode::Noisy).unwrap().name, "M");
    }
    #[test] fn modified_detects_change() {
        let a = params(&[]); let mut b = a.clone(); assert!(!a.modified(&b));
        b.exposure = 2.0; assert!(a.modified(&b));
    }
}
