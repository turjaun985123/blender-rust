// Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_texture.hh` (commit 7d892b4e).
// Backend logic over stand-in handles; native Metal/OpenGL calls are
// recorded as actions instead of being issued. No verbatim upstream code.
// #![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_texture.hh";
pub const ORIGINAL_LINES: u32 = 703;
pub const STATUS: &str = "written-partial: full MTLTexture class surface and pixel-format table condensed; native handles are stand-ins";

pub const MTL_MAX_MIPMAP_COUNT:i32=15; /* Max 16384x16384 */
pub const MTL_MAX_FBO_ATTACHED:i32=16;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]pub enum DepthTextureUpdateMode{Float,Int24,Int32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum TextureViewDirtyState{NotDirty=0,SwizzleDirty=1,MipDirty=2}
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct TextureUpdateRoutineSpecialization{pub input_data_type:String,pub output_data_type:String,pub component_count_input:i32,pub component_count_output:i32,pub tex_type:String,pub is_clear:bool}
impl TextureUpdateRoutineSpecialization{pub fn hash_key(&self)->String{format!("{}|{}|{}|{}|{}|{}",self.input_data_type,self.output_data_type,self.component_count_input,self.component_count_output,self.tex_type,self.is_clear)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]pub struct DepthTextureUpdateRoutineSpecialization{pub data_mode:DepthTextureUpdateMode}
#[derive(Clone,Debug,PartialEq,Eq,Hash)]
pub struct TextureReadRoutineSpecialization{pub input_data_type:String,pub output_data_type:String,pub component_count_input:i32,pub component_count_output:i32,pub tex_type:String,pub depth_format_mode:i32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct GpuSamplerState{pub filtering:u32,pub extend_x:u32,pub extend_yz:u32,pub custom_type:u32,pub sampler_type:u32}
impl GpuSamplerState{pub fn default_sampler()->Self{Self::default()}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]pub struct MtlSamplerState{pub state:GpuSamplerState}
impl MtlSamplerState{
    pub fn to_u32(self)->u32{self.state.filtering|(self.state.extend_x<<8)|(self.state.extend_yz<<12)|(self.state.custom_type<<16)|(self.state.sampler_type<<24)}
    pub fn to_u64(self)->u64{self.to_u32() as u64}
}
pub const DEFAULT_SAMPLER_STATE:MtlSamplerState=MtlSamplerState{state:GpuSamplerState{filtering:0,extend_x:0,extend_yz:0,custom_type:0,sampler_type:0}};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum TextureType{Tex1D,Tex2D,Tex3D,Cube,Buffer,Tex1DArray,Tex2DArray,CubeArray}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum MtlTextureType{Type1D,Type2D,Type3D,Cube,TextureBuffer,Type1DArray,Type2DArray,CubeArray}
pub fn to_metal_type(t:TextureType)->MtlTextureType{match t{TextureType::Tex1D=>MtlTextureType::Type1D,TextureType::Tex2D=>MtlTextureType::Type2D,TextureType::Tex3D=>MtlTextureType::Type3D,TextureType::Cube=>MtlTextureType::Cube,TextureType::Buffer=>MtlTextureType::TextureBuffer,TextureType::Tex1DArray=>MtlTextureType::Type1DArray,TextureType::Tex2DArray=>MtlTextureType::Type2DArray,TextureType::CubeArray=>MtlTextureType::CubeArray}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum DataFormat{Float,HalfFloat,Int,Uint,Ubyte,Uint248,Packed101111,Packed2101010}
pub fn tex_data_format_to_msl_type_str(t:DataFormat)->&'static str{match t{DataFormat::Float=>"float",DataFormat::HalfFloat=>"half",DataFormat::Int=>"int",DataFormat::Uint|DataFormat::Uint248=>"uint",DataFormat::Ubyte=>"uchar",DataFormat::Packed101111|DataFormat::Packed2101010=>"float"}}
pub fn tex_data_format_to_msl_texture_template_type(t:DataFormat)->&'static str{match t{DataFormat::Ubyte=>"ushort",_=>tex_data_format_to_msl_type_str(t)}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MtlPixelFormat{Invalid,R8Unorm,RG8Unorm,RGBA8Unorm,RGBA8UnormSrgb,BGRA8Unorm,BGRA8UnormSrgb,R16Unorm,R16Float,R32Float,RG32Float,RGBA16Float,RGBA32Float,R32Uint,Depth16Unorm,Depth32Float,Depth32FloatStencil8,Depth24UnormStencil8,Bgr10A2Unorm}
pub fn mtl_format_is_writable(f:MtlPixelFormat)->bool{!matches!(f,MtlPixelFormat::RGBA8UnormSrgb|MtlPixelFormat::BGRA8UnormSrgb|MtlPixelFormat::Depth16Unorm|MtlPixelFormat::Depth32Float|MtlPixelFormat::Depth32FloatStencil8|MtlPixelFormat::Bgr10A2Unorm|MtlPixelFormat::Depth24UnormStencil8)}
pub fn mtl_format_get_writeable_view_format(f:MtlPixelFormat)->MtlPixelFormat{match f{
    MtlPixelFormat::RGBA8UnormSrgb=>MtlPixelFormat::RGBA8Unorm,
    MtlPixelFormat::BGRA8UnormSrgb=>MtlPixelFormat::BGRA8Unorm,
    MtlPixelFormat::Depth16Unorm=>MtlPixelFormat::R16Unorm,
    MtlPixelFormat::Depth32Float=>MtlPixelFormat::R32Float,
    MtlPixelFormat::Depth32FloatStencil8|MtlPixelFormat::Bgr10A2Unorm|MtlPixelFormat::Depth24UnormStencil8=>MtlPixelFormat::Invalid,
    other=>other}}
pub fn get_mtl_format_num_components(f:MtlPixelFormat)->i32{match f{MtlPixelFormat::Invalid=>0,MtlPixelFormat::RG8Unorm|MtlPixelFormat::RG32Float=>2,MtlPixelFormat::RGBA8Unorm|MtlPixelFormat::RGBA8UnormSrgb|MtlPixelFormat::BGRA8Unorm|MtlPixelFormat::BGRA8UnormSrgb|MtlPixelFormat::RGBA16Float|MtlPixelFormat::RGBA32Float|MtlPixelFormat::Bgr10A2Unorm=>4,_=>1}}
pub fn get_mtl_format_bytesize(f:MtlPixelFormat)->usize{match f{MtlPixelFormat::Invalid=>0,MtlPixelFormat::R8Unorm=>1,MtlPixelFormat::RG8Unorm|MtlPixelFormat::R16Unorm|MtlPixelFormat::R16Float|MtlPixelFormat::Depth16Unorm=>2,MtlPixelFormat::RGBA16Float=>8,MtlPixelFormat::RGBA32Float=>16,MtlPixelFormat::RG32Float=>8,MtlPixelFormat::Depth32FloatStencil8=>8,_=>4}}
pub fn mtl_format_supports_blending(f:MtlPixelFormat)->bool{!matches!(f,MtlPixelFormat::Invalid|MtlPixelFormat::Depth16Unorm|MtlPixelFormat::Depth32Float|MtlPixelFormat::Depth32FloatStencil8|MtlPixelFormat::Depth24UnormStencil8|MtlPixelFormat::R32Uint)}
pub const MTL_TEXTURE_USAGE_UNKNOWN:u32=0;
pub const MTL_TEXTURE_USAGE_SHADER_READ:u32=1;
pub const MTL_TEXTURE_USAGE_SHADER_WRITE:u32=2;
pub const MTL_TEXTURE_USAGE_RENDER_TARGET:u32=4;
pub const MTL_TEXTURE_USAGE_PIXEL_FORMAT_VIEW:u32=8;
pub const MTL_TEXTURE_USAGE_SHADER_ATOMIC:u32=16;
pub const GPU_TEXTURE_USAGE_GENERAL:u32=0;
pub const GPU_TEXTURE_USAGE_SHADER_READ:u32=1;
pub const GPU_TEXTURE_USAGE_SHADER_WRITE:u32=2;
pub const GPU_TEXTURE_USAGE_ATTACHMENT:u32=4;
pub const GPU_TEXTURE_USAGE_FORMAT_VIEW:u32=8;
pub const GPU_TEXTURE_USAGE_HOST_READ:u32=16;
pub const GPU_TEXTURE_USAGE_ATOMIC:u32=32;
pub fn mtl_usage_from_gpu(usage:u32,atomic_supported:bool)->u32{
    if usage==GPU_TEXTURE_USAGE_GENERAL{return MTL_TEXTURE_USAGE_UNKNOWN;}
    let mut u=0;
    if usage&(GPU_TEXTURE_USAGE_SHADER_READ|GPU_TEXTURE_USAGE_HOST_READ)!=0{u|=MTL_TEXTURE_USAGE_SHADER_READ;}
    if usage&GPU_TEXTURE_USAGE_SHADER_WRITE!=0{u|=MTL_TEXTURE_USAGE_SHADER_WRITE;}
    if usage&GPU_TEXTURE_USAGE_ATTACHMENT!=0{u|=MTL_TEXTURE_USAGE_RENDER_TARGET;}
    if usage&GPU_TEXTURE_USAGE_FORMAT_VIEW!=0{u|=MTL_TEXTURE_USAGE_PIXEL_FORMAT_VIEW;}
    if atomic_supported&&usage&GPU_TEXTURE_USAGE_ATOMIC!=0{u|=MTL_TEXTURE_USAGE_SHADER_ATOMIC;}
    u}
pub fn gpu_usage_from_mtl(u:u32)->u32{
    if u==MTL_TEXTURE_USAGE_UNKNOWN{return GPU_TEXTURE_USAGE_GENERAL;}
    let mut g=GPU_TEXTURE_USAGE_SHADER_READ;
    if u&MTL_TEXTURE_USAGE_SHADER_WRITE!=0{g|=GPU_TEXTURE_USAGE_SHADER_WRITE;}
    if u&MTL_TEXTURE_USAGE_RENDER_TARGET!=0{g|=GPU_TEXTURE_USAGE_ATTACHMENT;}
    if u&MTL_TEXTURE_USAGE_PIXEL_FORMAT_VIEW!=0{g|=GPU_TEXTURE_USAGE_FORMAT_VIEW;}
    g}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ResourceMode{Default,External,Vbo,TextureView}
#[derive(Clone,Debug)]
pub struct MtlTexture{
    pub name:String,pub tex_type:TextureType,pub format:MtlPixelFormat,pub extent:[i32;3],
    pub mip_len:i32,pub resource_mode:ResourceMode,pub is_baked:bool,pub handle:Option<u64>,
    pub aligned_w:usize,pub tex_buffer_metadata:[i32;4],pub blit_fb_slice:u32,pub blit_fb_mip:u32,
    pub swizzle:[char;4],pub mip_range:(i32,i32),pub view_dirty_flags:i32,pub max_mips:i32,
    pub has_generated_mips:bool,pub usage:u32,pub is_dirty:bool,
}
impl MtlTexture{
    pub fn new(name:&str,tex_type:TextureType,format:MtlPixelFormat,extent:[i32;3])->Self{
        let max_mips=compute_max_mips(extent);
        Self{name:name.into(),tex_type,format,extent,mip_len:1,resource_mode:ResourceMode::Default,is_baked:false,handle:None,aligned_w:extent[0].max(0) as usize,tex_buffer_metadata:[extent[0],extent[1],extent[2],extent[0]],blit_fb_slice:0,blit_fb_mip:0,swizzle:['r','g','b','a'],mip_range:(0,0),view_dirty_flags:0,max_mips,has_generated_mips:false,usage:GPU_TEXTURE_USAGE_GENERAL,is_dirty:false}}
    pub fn has_custom_swizzle(&self)->bool{self.swizzle!=['r','g','b','a']}
    pub fn is_format_srgb(&self)->bool{matches!(self.format,MtlPixelFormat::RGBA8UnormSrgb|MtlPixelFormat::BGRA8UnormSrgb)}
    pub fn texture_is_baked(&self)->bool{self.is_baked}
    pub fn get_texture_metadata_ptr(&self)->&[i32;4]{&self.tex_buffer_metadata}
    pub fn mip_range_set(&mut self,min:i32,max:i32){self.mip_range=(min.max(0),max.max(min));self.view_dirty_flags|=TextureViewDirtyState::MipDirty as i32;}
    pub fn swizzle_set(&mut self,mask:[char;4]){self.swizzle=mask;self.view_dirty_flags|=TextureViewDirtyState::SwizzleDirty as i32;}
}
pub fn compute_max_mips(extent:[i32;3])->i32{let m=extent.iter().copied().max().unwrap_or(1).max(1);(32-m.leading_zeros() as i32).min(MTL_MAX_MIPMAP_COUNT)}
#[derive(Clone,Debug)]
pub struct MtlPixelBuffer{pub size:usize,pub data:Vec<u8>,pub mapped:bool,pub handle:u64}
impl MtlPixelBuffer{pub fn new(size:usize)->Self{Self{size,data:vec![0;size],mapped:false,handle:1}}
pub fn map(&mut self)->&mut[u8]{self.mapped=true;&mut self.data}
pub fn unmap(&mut self){self.mapped=false;}
pub fn get_size(&self)->usize{self.size}
pub fn get_native_handle(&self)->u64{self.handle}}
#[cfg(test)]mod tests{use super::*;
#[test]fn sampler_packing(){let s=MtlSamplerState{state:GpuSamplerState{filtering:1,extend_x:2,extend_yz:3,custom_type:4,sampler_type:5}};assert_eq!(s.to_u32(),1|(2<<8)|(3<<12)|(4<<16)|(5<<24));}
#[test]fn writable_views(){assert!(!mtl_format_is_writable(MtlPixelFormat::Depth32Float));assert_eq!(mtl_format_get_writeable_view_format(MtlPixelFormat::Depth32Float),MtlPixelFormat::R32Float);}
#[test]fn mip_count(){assert_eq!(compute_max_mips([16384,16384,1]),15);assert_eq!(compute_max_mips([1,1,1]),1);}}
