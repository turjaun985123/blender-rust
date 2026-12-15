//! Rust mirror of `source/blender/gpu/intern/gpu_texture_private.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_texture_private.hh";
pub const ORIGINAL_LINES: u32 = 924;
pub const STATUS: &str = "written-partial: native texture/pixel-buffer allocation and backend virtual overrides omitted; format tables and CPU geometry mirrored";

pub const GPU_IMAGE_SLOT_MAX:usize=8;
pub mod format_flag{
    pub const DEPTH:u32=1<<0;
    pub const STENCIL:u32=1<<1;
    pub const INTEGER:u32=1<<2;
    pub const NORMALIZED_INTEGER:u32=1<<3;
    pub const FLOAT:u32=1<<4;
    pub const COMPRESSED:u32=1<<5;
    pub const SRGB:u32=1<<6;
    pub const SIGNED:u32=1<<7;
    pub const DEPTH_STENCIL:u32=DEPTH|STENCIL;
}
pub mod texture_type{
    pub const T1D:u32=1<<0;
    pub const T2D:u32=1<<1;
    pub const T3D:u32=1<<2;
    pub const CUBE:u32=1<<3;
    pub const ARRAY:u32=1<<4;
    pub const BUFFER:u32=1<<5;
    pub const T1D_ARRAY:u32=T1D|ARRAY;
    pub const T2D_ARRAY:u32=T2D|ARRAY;
    pub const CUBE_ARRAY:u32=CUBE|ARRAY;
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum SamplerFormat{
    Float=0,Int=1,Uint=2,Depth=3}
impl SamplerFormat{
    pub const MAX:u32=4;
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum FormatKind{
    Snorm,Unorm,Sint,Uint,Sfloat,Depth,DepthStencil,Srgb,Compressed,CompressedSrgb}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum TextureFormat{
    Invalid,Snorm_8,
    Snorm_8_8,
    Snorm_8_8_8,
    Snorm_8_8_8_8,
    Snorm_16,
    Snorm_16_16,
    Snorm_16_16_16,
    Snorm_16_16_16_16,
    Unorm_8,
    Unorm_8_8,
    Unorm_8_8_8,
    Unorm_8_8_8_8,
    Unorm_16,
    Unorm_16_16,
    Unorm_16_16_16,
    Unorm_16_16_16_16,
    Sint_8,
    Sint_8_8,
    Sint_8_8_8,
    Sint_8_8_8_8,
    Sint_16,
    Sint_16_16,
    Sint_16_16_16,
    Sint_16_16_16_16,
    Sint_32,
    Sint_32_32,
    Sint_32_32_32,
    Sint_32_32_32_32,
    Uint_8,
    Uint_8_8,
    Uint_8_8_8,
    Uint_8_8_8_8,
    Uint_16,
    Uint_16_16,
    Uint_16_16_16,
    Uint_16_16_16_16,
    Uint_32,
    Uint_32_32,
    Uint_32_32_32,
    Uint_32_32_32_32,
    Sfloat_16,
    Sfloat_16_16,
    Sfloat_16_16_16,
    Sfloat_16_16_16_16,
    Sfloat_32,
    Sfloat_32_32,
    Sfloat_32_32_32,
    Sfloat_32_32_32_32,
    Unorm_10_10_10_2,
    Uint_10_10_10_2,
    Ufloat_11_11_10,
    Ufloat_9_9_9_Exp5,
    Unorm_16_Depth,
    Sfloat_32_Depth,
    Sfloat_32_Depth_Uint_8,
    Srgba_8_8_8,
    Srgba_8_8_8_8,
    Snorm_Dxt1,
    Snorm_Dxt3,
    Snorm_Dxt5,
    Srgb_Dxt1,
    Srgb_Dxt3,
    Srgb_Dxt5}
pub const FORMAT_INFO:&[(&str,FormatKind,u32,u32)]=&[("Snorm_8",FormatKind::Snorm,8,1),
("Snorm_8_8",FormatKind::Snorm,8,2),
("Snorm_8_8_8",FormatKind::Snorm,8,3),
("Snorm_8_8_8_8",FormatKind::Snorm,8,4),
("Snorm_16",FormatKind::Snorm,16,1),
("Snorm_16_16",FormatKind::Snorm,16,2),
("Snorm_16_16_16",FormatKind::Snorm,16,3),
("Snorm_16_16_16_16",FormatKind::Snorm,16,4),
("Unorm_8",FormatKind::Unorm,8,1),
("Unorm_8_8",FormatKind::Unorm,8,2),
("Unorm_8_8_8",FormatKind::Unorm,8,3),
("Unorm_8_8_8_8",FormatKind::Unorm,8,4),
("Unorm_16",FormatKind::Unorm,16,1),
("Unorm_16_16",FormatKind::Unorm,16,2),
("Unorm_16_16_16",FormatKind::Unorm,16,3),
("Unorm_16_16_16_16",FormatKind::Unorm,16,4),
("Sint_8",FormatKind::Sint,8,1),
("Sint_8_8",FormatKind::Sint,8,2),
("Sint_8_8_8",FormatKind::Sint,8,3),
("Sint_8_8_8_8",FormatKind::Sint,8,4),
("Sint_16",FormatKind::Sint,16,1),
("Sint_16_16",FormatKind::Sint,16,2),
("Sint_16_16_16",FormatKind::Sint,16,3),
("Sint_16_16_16_16",FormatKind::Sint,16,4),
("Sint_32",FormatKind::Sint,32,1),
("Sint_32_32",FormatKind::Sint,32,2),
("Sint_32_32_32",FormatKind::Sint,32,3),
("Sint_32_32_32_32",FormatKind::Sint,32,4),
("Uint_8",FormatKind::Uint,8,1),
("Uint_8_8",FormatKind::Uint,8,2),
("Uint_8_8_8",FormatKind::Uint,8,3),
("Uint_8_8_8_8",FormatKind::Uint,8,4),
("Uint_16",FormatKind::Uint,16,1),
("Uint_16_16",FormatKind::Uint,16,2),
("Uint_16_16_16",FormatKind::Uint,16,3),
("Uint_16_16_16_16",FormatKind::Uint,16,4),
("Uint_32",FormatKind::Uint,32,1),
("Uint_32_32",FormatKind::Uint,32,2),
("Uint_32_32_32",FormatKind::Uint,32,3),
("Uint_32_32_32_32",FormatKind::Uint,32,4),
("Sfloat_16",FormatKind::Sfloat,16,1),
("Sfloat_16_16",FormatKind::Sfloat,16,2),
("Sfloat_16_16_16",FormatKind::Sfloat,16,3),
("Sfloat_16_16_16_16",FormatKind::Sfloat,16,4),
("Sfloat_32",FormatKind::Sfloat,32,1),
("Sfloat_32_32",FormatKind::Sfloat,32,2),
("Sfloat_32_32_32",FormatKind::Sfloat,32,3),
("Sfloat_32_32_32_32",FormatKind::Sfloat,32,4),
("Unorm_10_10_10_2",FormatKind::Unorm,10,4),
("Uint_10_10_10_2",FormatKind::Uint,10,4),
("Ufloat_11_11_10",FormatKind::Sfloat,11,3),
("Ufloat_9_9_9_Exp5",FormatKind::Sfloat,9,3),
("Unorm_16_Depth",FormatKind::Depth,16,1),
("Sfloat_32_Depth",FormatKind::Depth,32,1),
("Sfloat_32_Depth_Uint_8",FormatKind::DepthStencil,32,2),
("Srgba_8_8_8",FormatKind::Srgb,8,3),
("Srgba_8_8_8_8",FormatKind::Srgb,8,4),
("Snorm_Dxt1",FormatKind::Compressed,4,4),
("Snorm_Dxt3",FormatKind::Compressed,8,4),
("Snorm_Dxt5",FormatKind::Compressed,8,4),
("Srgb_Dxt1",FormatKind::CompressedSrgb,4,4),
("Srgb_Dxt3",FormatKind::CompressedSrgb,8,4),
("Srgb_Dxt5",FormatKind::CompressedSrgb,8,4)];
impl TextureFormat{
    pub fn info(self)->Option<(&'static str,FormatKind,u32,u32)>{
        if self==Self::Invalid{
            None}
        else{
            Some(FORMAT_INFO[self as usize-1])}
    }
    pub fn component_len(self)->u32{
        self.info().map_or(0,|i|i.3)}
    pub fn component_bits(self)->u32{
        self.info().map_or(0,|i|i.2)}
    pub fn kind(self)->Option<FormatKind>{
        self.info().map(|i|i.1)}
    pub fn bytes_per_texel(self)->usize{
        match self.kind(){
            Some(FormatKind::Compressed|FormatKind::CompressedSrgb)=>0,Some(_)=>((self.component_bits()*self.component_len()+7)/8) as usize,None=>0}
    }
    pub fn block_size(self)->(u32,u32){
        match self.kind(){
            Some(FormatKind::Compressed|FormatKind::CompressedSrgb)=>(4,4),_=>(1,1)}
    }
    pub fn block_bytes(self)->usize{
        match self{
            Self::Snorm_Dxt1|Self::Srgb_Dxt1=>8,Self::Snorm_Dxt3|Self::Snorm_Dxt5|Self::Srgb_Dxt3|Self::Srgb_Dxt5=>16,_=>self.bytes_per_texel()}
    }
    pub fn format_flag(self)->u32{
        use format_flag::*;
        match self.kind(){
            Some(FormatKind::Depth)=>DEPTH,Some(FormatKind::DepthStencil)=>DEPTH_STENCIL,Some(FormatKind::Sint)=>INTEGER|SIGNED,Some(FormatKind::Uint)=>INTEGER,Some(FormatKind::Snorm)=>NORMALIZED_INTEGER|SIGNED,Some(FormatKind::Unorm)=>NORMALIZED_INTEGER,Some(FormatKind::Sfloat)=>FLOAT,Some(FormatKind::Srgb)=>SRGB|NORMALIZED_INTEGER,Some(FormatKind::Compressed)=>COMPRESSED|NORMALIZED_INTEGER,Some(FormatKind::CompressedSrgb)=>COMPRESSED|SRGB,None=>0}
    }
    pub fn is_half_float(self)->bool{
        matches!(self.kind(),Some(FormatKind::Sfloat))&&self.component_bits()==16}
    pub fn is_half_integer(self)->bool{
        matches!(self.kind(),Some(FormatKind::Sint|FormatKind::Uint))&&self.component_bits()==16}
    pub fn sampler_format(self)->SamplerFormat{
        match self.kind(){
            Some(FormatKind::Sint)=>SamplerFormat::Int,Some(FormatKind::Uint)=>SamplerFormat::Uint,Some(FormatKind::Depth|FormatKind::DepthStencil)=>SamplerFormat::Depth,_=>SamplerFormat::Float}
    }
    pub fn framebuffer_bits(self)->u32{
        let f=self.format_flag();
        if f&format_flag::DEPTH_STENCIL==format_flag::DEPTH_STENCIL{
            3}
        else if f&format_flag::DEPTH!=0{
            1}
        else if f&format_flag::STENCIL!=0{
            2}
        else{
            4}
    }
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum DataFormat{
    Ubyte,Byte,Ushort,Short,Uint,Int,HalfFloat,Float,Uint24_8,Packed10_11_11,Packed2_10_10_10,Compressed}
impl DataFormat{
    pub fn byte_size(self)->usize{
        match self{
            Self::Ubyte|Self::Byte=>1,Self::Ushort|Self::Short|Self::HalfFloat=>2,Self::Uint|Self::Int|Self::Float|Self::Uint24_8|Self::Packed10_11_11|Self::Packed2_10_10_10=>4,Self::Compressed=>0}
    }
}
pub fn validate_data_format(fmt:TextureFormat,data:DataFormat)->bool{
    match fmt.kind(){
        None=>false,Some(FormatKind::Compressed|FormatKind::CompressedSrgb)=>data==DataFormat::Compressed,
        Some(FormatKind::Sfloat)=>matches!(data,DataFormat::Float|DataFormat::HalfFloat),
        Some(FormatKind::Sint)=>matches!(data,DataFormat::Byte|DataFormat::Short|DataFormat::Int),
        Some(FormatKind::Uint)=>matches!(data,DataFormat::Ubyte|DataFormat::Ushort|DataFormat::Uint),
        Some(FormatKind::Depth|FormatKind::DepthStencil)=>matches!(data,DataFormat::Float|DataFormat::Uint24_8|DataFormat::Ushort),
        _=>matches!(data,DataFormat::Ubyte|DataFormat::Ushort|DataFormat::Float)}
}
pub fn to_texture_data_format(fmt:TextureFormat)->DataFormat{
    match fmt.kind(){
        Some(FormatKind::Sfloat)if fmt.component_bits()==16=>DataFormat::HalfFloat,Some(FormatKind::Sfloat)=>DataFormat::Float,Some(FormatKind::Sint)=>match fmt.component_bits(){
            8=>DataFormat::Byte,16=>DataFormat::Short,_=>DataFormat::Int},Some(FormatKind::Uint)=>match fmt.component_bits(){
            8=>DataFormat::Ubyte,16=>DataFormat::Ushort,_=>DataFormat::Uint},Some(FormatKind::Compressed|FormatKind::CompressedSrgb)=>DataFormat::Compressed,_=>if fmt.component_bits()<=8{
            DataFormat::Ubyte}
        else{
            DataFormat::Ushort}
    }
}
#[derive(Clone,Debug,PartialEq)] pub enum TextureAction{
    Init{
        kind:u32,w:i32,h:i32,d:i32,mips:i32},InitView{
        src:u64},AttachTo(u64),DetachFrom(u64),Update{
        mip:i32,bytes:usize},UsageSet(u32),Free}
#[derive(Clone,Debug)] pub struct Texture{
    pub id:u64,pub name:String,pub tex_type:u32,pub format:TextureFormat,pub w:i32,pub h:i32,pub d:i32,pub mip_count:i32,pub usage:u32,pub sampler_state:u32,pub ref_count:i32,pub is_view:bool,pub view_src:Option<u64>,pub original_size:[i32;
    2],pub py_ref:Option<u64>,pub actions:Vec<TextureAction>}
impl Texture{
    pub fn new(id:u64,name:&str)->Self{
        Self{
            id,name:name.into(),tex_type:texture_type::T2D,format:TextureFormat::Invalid,w:0,h:0,d:0,mip_count:1,usage:0,sampler_state:0,ref_count:1,is_view:false,view_src:None,original_size:[0,0],py_ref:None,actions:vec![]}
    }
    fn init(&mut self,kind:u32,w:i32,h:i32,d:i32,mips:i32,fmt:TextureFormat){
        self.tex_type=kind;
        self.w=w;
        self.h=h;
        self.d=d;
        self.mip_count=mips.max(1);
        self.format=fmt;
        self.actions.push(TextureAction::Init{
            kind,w,h,d,mips});
    }
    pub fn init_1d(&mut self,w:i32,mips:i32,f:TextureFormat){
        self.init(texture_type::T1D,w,1,1,mips,f)}
    pub fn init_2d(&mut self,w:i32,h:i32,mips:i32,f:TextureFormat){
        self.init(texture_type::T2D,w,h,1,mips,f)}
    pub fn init_2d_array(&mut self,w:i32,h:i32,layers:i32,mips:i32,f:TextureFormat){
        self.init(texture_type::T2D_ARRAY,w,h,layers,mips,f)}
    pub fn init_3d(&mut self,w:i32,h:i32,d:i32,mips:i32,f:TextureFormat){
        self.init(texture_type::T3D,w,h,d,mips,f)}
    pub fn init_cubemap(&mut self,size:i32,mips:i32,f:TextureFormat){
        self.init(texture_type::CUBE,size,size,6,mips,f)}
    pub fn init_buffer(&mut self,w:i32,f:TextureFormat){
        self.init(texture_type::BUFFER,w,1,1,1,f)}
    pub fn init_view(&mut self,src:u64,fmt:TextureFormat){
        self.is_view=true;
        self.view_src=Some(src);
        self.format=fmt;
        self.actions.push(TextureAction::InitView{
            src});
    }
    pub fn attach_to(&mut self,fb:u64){
        self.actions.push(TextureAction::AttachTo(fb));
    }
    pub fn detach_from(&mut self,fb:u64){
        self.actions.push(TextureAction::DetachFrom(fb));
    }
    pub fn update(&mut self,mip:i32,bytes:usize){
        self.actions.push(TextureAction::Update{
            mip,bytes});
    }
    pub fn usage_set(&mut self,u:u32){
        self.usage=u;
        self.actions.push(TextureAction::UsageSet(u));
    }
    pub fn usage_get(&self)->u32{
        self.usage}
    pub fn width_get(&self)->i32{
        self.w}
    pub fn height_get(&self)->i32{
        self.h}
    pub fn depth_get(&self)->i32{
        self.d}
    pub fn is_texture_view(&self)->bool{
        self.is_view}
    pub fn mip_width_get(&self,mip:i32)->i32{
        (self.w>>mip.max(0)).max(1)}
    pub fn mip_height_get(&self,mip:i32)->i32{
        (self.h>>mip.max(0)).max(1)}
    pub fn mip_depth_get(&self,mip:i32)->i32{
        if self.tex_type&texture_type::ARRAY!=0{
            self.d}
        else{
            (self.d>>mip.max(0)).max(1)}
    }
    pub fn mip_size_get(&self,mip:i32)->[i32;
    3]{
        [self.mip_width_get(mip),self.mip_height_get(mip),self.mip_depth_get(mip)]}
    pub fn dimensions_count(&self)->i32{
        if self.tex_type&texture_type::T3D!=0{
            3}
        else if self.tex_type&texture_type::T2D!=0||self.tex_type&texture_type::CUBE!=0{
            2}
        else{
            1}
    }
    pub fn layer_count(&self)->i32{
        if self.tex_type&texture_type::ARRAY!=0||self.tex_type&texture_type::CUBE!=0{
            self.d}
        else{
            1}
    }
    pub fn mip_count(&self)->i32{
        self.mip_count}
    pub fn mip_map_range(&self)->std::ops::Range<i32>{
        0..self.mip_count}
    pub fn layer_range(&self)->std::ops::Range<i32>{
        0..self.layer_count()}
    pub fn format_get(&self)->TextureFormat{
        self.format}
    pub fn format_flag_get(&self)->u32{
        self.format.format_flag()}
    pub fn type_get(&self)->u32{
        self.tex_type}
    pub fn attachment_type(&self)->u32{
        self.format.framebuffer_bits()}
    pub fn read_size_get(&self,mip:i32)->usize{
        let s=self.mip_size_get(mip);
        let (bw,bh)=self.format.block_size();
        let blocks=((s[0] as u32+bw-1)/bw)*((s[1] as u32+bh-1)/bh);
        blocks as usize*s[2].max(1) as usize*self.format.block_bytes()}
    pub fn memory_usage(&self)->usize{
        (0..self.mip_count).map(|m|self.read_size_get(m)).sum()}
}
#[derive(Clone,Debug,PartialEq)] pub enum PixelBufferAction{
    Alloc(usize),Free,Map,Unmap,NativeHandle}
pub struct PixelBuffer{
    pub size:usize,pub data:Vec<u8>,pub mapped:bool,pub actions:Vec<PixelBufferAction>}
impl PixelBuffer{
    pub fn new(size:usize)->Self{
        Self{
            size,data:vec![0;
            size],mapped:false,actions:vec![PixelBufferAction::Alloc(size)]}
    }
    pub fn map(&mut self)->&mut[u8]{
        self.mapped=true;
        self.actions.push(PixelBufferAction::Map);
        &mut self.data}
    pub fn unmap(&mut self){
        self.mapped=false;
        self.actions.push(PixelBufferAction::Unmap);
    }
    pub fn native_handle(&mut self)->u64{
        self.actions.push(PixelBufferAction::NativeHandle);
        0}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn mip_sizes(){
        let mut t=Texture::new(1,"t");
        t.init_2d(64,32,4,TextureFormat::Unorm_8_8_8_8);
        assert_eq!(t.mip_size_get(2),[16,8,1]);
        assert_eq!(t.read_size_get(0),64*32*4);
    }
    #[test]fn flags(){
        assert!(TextureFormat::Sfloat_32_Depth_Uint_8.format_flag()&format_flag::DEPTH_STENCIL==format_flag::DEPTH_STENCIL);
    }
}
