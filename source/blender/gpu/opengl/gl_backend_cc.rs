// Rust conversion of upstream Blender `source/blender/gpu/opengl/gl_backend.cc` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_backend.cc";
pub const ORIGINAL_LINES: u32 = 870;
pub const STATUS: &str = "written-partial: native glGetString/glGetIntegerv capability queries and epoxy extension checks recorded as inputs/actions; driver-version tables condensed";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Vendor{Unknown,AmdMesa,Amd,Nvidia,Intel,Nouveau,Mesa,Microsoft,Apple,Software}
pub fn detect_vendor(vendor:&str,renderer:&str,version:&str)->Vendor{
    if vendor.is_empty(){return Vendor::Unknown;}
    if renderer.contains("Mesa DRI R")||(renderer.contains("Radeon")&&(vendor.contains("X.Org")||version.contains("Mesa")))||(renderer.contains("AMD")&&(vendor.contains("X.Org")||version.contains("Mesa")))||(renderer.contains("Gallium ")&&(renderer.contains(" on ATI ")||renderer.contains(" on AMD "))){return Vendor::AmdMesa;}
    if vendor.contains("ATI")||vendor.contains("AMD"){return Vendor::Amd;}
    if vendor.contains("NVIDIA"){return Vendor::Nvidia;}
    if vendor.contains("Intel")||renderer.contains("Mesa DRI Intel")||renderer.contains("Mesa DRI Mobile Intel"){return Vendor::Intel;}
    if renderer.contains("Nouveau")||vendor.contains("nouveau"){return Vendor::Nouveau;}
    if vendor.contains("Mesa"){return Vendor::Mesa;}
    if vendor.contains("Microsoft"){return Vendor::Microsoft;}
    if vendor.contains("Apple"){return Vendor::Apple;}
    if renderer.contains("Apple Software Renderer")||renderer.contains("llvmpipe")||renderer.contains("softpipe"){return Vendor::Software;}
    Vendor::Unknown}
pub fn match_renderer(renderer:&str,items:&[&str])->bool{items.iter().any(|i|renderer.ends_with(i)||renderer.contains(&format!(" {} ",i)))}
/// Parse digit groups where the format has '0' runs; other format chars must match.
pub fn parse_version(version:&str,format:&str)->Option<Vec<i32>>{
    let v:Vec<char>=version.chars().collect();let f:Vec<char>=format.chars().collect();
    // Find a starting offset where the format matches (upstream scans the string).
    'outer:for start in 0..=v.len().saturating_sub(1){
        let mut out=vec![];let mut vi=start;let mut fi=0;
        while fi<f.len(){
            if f[fi]=='0'{let mut num=String::new();while fi<f.len()&&f[fi]=='0'{fi+=1;}
                while vi<v.len()&&v[vi].is_ascii_digit(){num.push(v[vi]);vi+=1;}
                if num.is_empty(){continue 'outer;}out.push(num.parse().ok()?);}
            else if f[fi]=='Q'{ // single non-digit wildcard group in upstream formats
                if vi>=v.len(){continue 'outer;}vi+=1;fi+=1;}
            else{if vi>=v.len()||v[vi]!=f[fi]{continue 'outer;}vi+=1;fi+=1;}}
        if !out.is_empty(){return Some(out);}}
    None}
pub fn is_bad_amd_driver(version:&str)->bool{
    let s=format!("{} ",version);
    for fmt in [" 00.00.00.00 "," 00.00.0.000000 "," 00.00.00.000000 "," 00.00.000000 "," 00.00.00 "," 00.00.0 "," 00.0.00 "," 00.Q0."]{
        if let Some(v)=parse_version(&s,fmt){return v[0]<23;}}
    for fmt in [" 00.00.00000.00000 "," 00.00.00000.0000 "," 00.00.0000.00000 "]{
        if let Some(v)=parse_version(&s,fmt){return v[0]<31||(v[0]==31&&v.get(2).copied().unwrap_or(0)<21001);}}
    true /* Unknown version: assume bad, as upstream. */}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Capabilities{
    pub max_texture_size:i32,pub max_texture_3d_size:i32,pub max_texture_layers:i32,pub max_textures:i32,
    pub max_images:i32,pub max_vertex_attribs:i32,pub max_varying_floats:i32,pub max_uniforms_vert:i32,pub max_uniforms_frag:i32,
    pub max_uniform_buffer_size:i32,pub max_storage_buffer_size:i64,pub max_shader_storage_buffer_bindings:i32,
    pub max_compute_shader_storage_blocks:i32,pub max_buffer_texture_size:i32,pub storage_buffer_alignment:i32,
    pub max_work_group_count:[i32;3],pub max_work_group_size:[i32;3],pub max_batch_vertices:i32,pub max_batch_indices:i32,
    pub geometry_shader_support:bool,pub multi_viewport_support:bool,pub hdr_viewport_support:bool,
    pub stencil_export_support:bool,pub srgb_write_view_support:bool,pub mem_stats_support:bool,
    pub use_subprocess_shader_compilations:bool,pub max_parallel_compilations:i32,pub minimum_per_vertex_stride:i32,
    pub depth_blitting_workaround:bool,pub stencil_classify_buffer_workaround:bool,pub texture_pool_workaround:bool,
    pub frontbuffer_read_workaround:bool,pub use_hq_normals_workaround:bool,pub use_main_context_workaround:bool,
    pub vertex_pipeline_stores_and_atomics_support:bool,pub extensions:Vec<String>,
}
impl Capabilities{
    pub fn has_extension(&self,name:&str)->bool{self.extensions.iter().any(|e|e==name)}
    pub fn extension_get(&self,i:usize)->Option<&str>{self.extensions.get(i).map(|s|s.as_str())}
}
#[derive(Clone,Debug,PartialEq)]
pub enum Action{PlatformInit,PlatformExit,LogExtensions(usize),LogWorkarounds,TexturePoolAlloc,SamplersInit,SamplersFree}
#[derive(Clone,Debug,Default)]
pub struct GlBackend{pub vendor:Vendor,pub vendor_str:String,pub renderer:String,pub version:String,pub gl_version:(i32,i32),pub caps:Capabilities,pub actions:Vec<Action>}
impl Default for Vendor{fn default()->Self{Self::Unknown}}
impl GlBackend{
    pub fn platform_init(&mut self,vendor:&str,renderer:&str,version:&str,gl_version:(i32,i32))->Result<(),String>{
        self.vendor_str=vendor.into();self.renderer=renderer.into();self.version=version.into();self.gl_version=gl_version;
        self.vendor=detect_vendor(vendor,renderer,version);
        self.actions.push(Action::PlatformInit);
        if gl_version<(4,3){return Err(format!("OpenGL {}.{} below required 4.3",gl_version.0,gl_version.1));}
        Ok(())}
    pub fn platform_exit(&mut self){self.actions.push(Action::PlatformExit);}
    pub fn capabilities_init(&mut self,raw:&[(String,i64)]){
        for (k,v) in raw{let vi=*v as i32;match k.as_str(){
            "GL_MAX_TEXTURE_SIZE"=>self.caps.max_texture_size=vi,
            "GL_MAX_3D_TEXTURE_SIZE"=>self.caps.max_texture_3d_size=vi,
            "GL_MAX_ARRAY_TEXTURE_LAYERS"=>self.caps.max_texture_layers=vi,
            "GL_MAX_TEXTURE_IMAGE_UNITS"=>self.caps.max_textures=vi,
            "GL_MAX_IMAGE_UNITS"=>self.caps.max_images=vi,
            "GL_MAX_VERTEX_ATTRIBS"=>self.caps.max_vertex_attribs=vi,
            "GL_MAX_VARYING_FLOATS"=>self.caps.max_varying_floats=vi,
            "GL_MAX_VERTEX_UNIFORM_COMPONENTS"=>self.caps.max_uniforms_vert=vi/4,
            "GL_MAX_FRAGMENT_UNIFORM_COMPONENTS"=>self.caps.max_uniforms_frag=vi/4,
            "GL_MAX_UNIFORM_BLOCK_SIZE"=>self.caps.max_uniform_buffer_size=vi,
            "GL_MAX_SHADER_STORAGE_BLOCK_SIZE"=>self.caps.max_storage_buffer_size=*v,
            "GL_MAX_SHADER_STORAGE_BUFFER_BINDINGS"=>self.caps.max_shader_storage_buffer_bindings=vi,
            "GL_MAX_COMPUTE_SHADER_STORAGE_BLOCKS"=>self.caps.max_compute_shader_storage_blocks=vi,
            "GL_MAX_TEXTURE_BUFFER_SIZE"=>self.caps.max_buffer_texture_size=vi,
            "GL_SHADER_STORAGE_BUFFER_OFFSET_ALIGNMENT"=>self.caps.storage_buffer_alignment=vi,
            "GL_MAX_ELEMENTS_VERTICES"=>self.caps.max_batch_vertices=vi,
            "GL_MAX_ELEMENTS_INDICES"=>self.caps.max_batch_indices=vi,
            _=>{}}}
        self.caps.geometry_shader_support=self.caps.has_extension("GL_ARB_geometry_shader4")||self.gl_version>=(3,2);
        self.caps.minimum_per_vertex_stride=if self.vendor==Vendor::Amd{1}else{0};
    }
    pub fn detect_workarounds(&mut self,force:bool){
        if force{self.caps.depth_blitting_workaround=true;self.caps.stencil_classify_buffer_workaround=true;
            self.caps.texture_pool_workaround=true;self.caps.frontbuffer_read_workaround=true;self.caps.hdr_viewport_support=false;self.caps.stencil_export_support=false;}
        if ["AMD VERDE","AMD KAVERI","AMD TAHITI"].iter().any(|r|self.renderer.contains(r)){self.caps.texture_pool_workaround=true;}
        if ["Mesa 20.","Mesa 21.","Mesa 22.","Mesa 23."].iter().any(|v|self.version.contains(v)){self.caps.use_hq_normals_workaround=true;}
    }
    pub fn log_extensions(&mut self){self.actions.push(Action::LogExtensions(self.caps.extensions.len()));}
    pub fn log_workarounds(&mut self){self.actions.push(Action::LogWorkarounds);}
    pub fn texturepool_alloc(&mut self)->u64{self.actions.push(Action::TexturePoolAlloc);1}
}
#[cfg(test)]mod tests{use super::*;
#[test]fn vendor_detection(){assert_eq!(detect_vendor("NVIDIA Corporation","GeForce","4.6"),Vendor::Nvidia);assert_eq!(detect_vendor("X.Org","Radeon RX","Mesa 24"),Vendor::AmdMesa);assert_eq!(detect_vendor("","llvmpipe",""),Vendor::Unknown);}
#[test]fn amd_driver_versions(){assert!(is_bad_amd_driver("4.6 22.10.1"));assert!(!is_bad_amd_driver("4.6 23.10.1"));}
#[test]fn caps_mapping(){let mut b=GlBackend::default();b.capabilities_init(&[("GL_MAX_TEXTURE_SIZE".into(),16384),("GL_MAX_VERTEX_UNIFORM_COMPONENTS".into(),4096)]);assert_eq!(b.caps.max_texture_size,16384);assert_eq!(b.caps.max_uniforms_vert,1024);}}
