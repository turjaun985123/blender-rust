//! PNG via OpenImageIO.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/format_png.cc";
pub const ORIGINAL_LINES: u32 = 85;
pub const STATUS: &str = "written-partial: OIIO codec behind OiioProvider trait";
pub const FILE_EXTENSIONS: &[&str] = &[".png"];

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ImBufFlags(pub u32);
impl ImBufFlags{pub const ZERO:Self=Self(0);
    pub const ALPHA_DETECT:Self=Self(16);pub const ALPHA_PREMUL:Self=Self(32);
    pub const BYTE_DATA:Self=Self(1);
    pub fn contains(self,o:Self)->bool{self.0&o.0==o.0}}
impl std::ops::BitOrAssign for ImBufFlags{fn bitor_assign(&mut self,o:Self){self.0|=o.0;}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TypeDesc{Uint8,Uint16,Float}
#[derive(Clone,Debug,PartialEq)]
pub enum Attr{Int(i32),Float(f32),String(String)}
#[derive(Clone,Debug,Default)]
pub struct ImageSpec{pub nchannels:usize,pub format:Option<TypeDesc>,
    pub alpha_channel:i32,pub attributes:Vec<(String,Attr)>}
impl ImageSpec{
    pub fn set(&mut self,n:&str,v:Attr){
        self.attributes.retain(|(k,_)|k!=n);
        self.attributes.push((n.to_string(),v));}
    pub fn get_int(&self,n:&str,d:i32)->i32{
        self.attributes.iter().find(|(k,_)|k==n)
            .map_or(d,|(_,v)|if let Attr::Int(i)=v{*i}else{d})}
    pub fn get_string(&self,n:&str)->String{
        self.attributes.iter().find(|(k,_)|k==n)
            .map_or(String::new(),|(_,v)|
                if let Attr::String(s)=v{s.clone()}else{String::new()})}}
#[derive(Clone,Debug,Default)]
pub struct ImBuf{pub x:usize,pub y:usize,pub color_mode_channels:usize,
    pub flags:ImBufFlags,pub foptions_flag:u32,pub foptions_quality:f32,
    pub foptions_compress:i32,pub has_float:bool,pub has_byte:bool,
    pub float_colorspace:bool,pub colorspace_is_data:bool,
    pub byte_data:Vec<u8>,pub float_data:Vec<f32>}
#[derive(Clone,Debug,Default)]
pub struct ImFileColorSpace{pub is_hdr_float:bool,
    pub metadata_colorspace:String}
#[derive(Clone,Debug)]
pub struct ReadContext<'a>{pub mem:&'a [u8],pub file_format:&'a str,
    pub file_type:&'a str,pub flags:ImBufFlags,pub use_all_planes:bool,
    pub use_metadata_colorspace:bool}
impl<'a> ReadContext<'a>{
    pub fn new(mem:&'a [u8],f:&'a str,t:&'a str,flags:ImBufFlags)->Self{
        Self{mem,file_format:f,file_type:t,flags,use_all_planes:false,
            use_metadata_colorspace:false}}}
#[derive(Clone,Debug)]
pub struct WriteContext{pub file_format:String,pub flags:ImBufFlags,
    pub prefer_float:bool,pub ibuf:ImBuf,pub padded:Option<Vec<u8>>}
pub trait OiioProvider{
    fn check(&mut self,mem:&[u8],format:&str)->bool;
    fn read(&mut self,ctx:&ReadContext,config:&ImageSpec,
        cs:&mut ImFileColorSpace)->Option<(ImBuf,ImageSpec)>;
    fn write(&mut self,ctx:&WriteContext,spec:&ImageSpec,path:&str)->bool;
    fn write_buffer(&mut self,ctx:&WriteContext,spec:&ImageSpec)->Vec<u8>;
    fn create_write_spec(&mut self,ctx:&WriteContext,channels:usize,
        format:TypeDesc)->ImageSpec{
        ImageSpec{nchannels:channels,format:Some(format),
            alpha_channel:if channels==2{1}else{-1},attributes:Vec::new()}}
}
fn write_context(format:&str,ibuf:&ImBuf,flags:ImBufFlags,
    prefer_float:bool)->WriteContext{
    WriteContext{file_format:format.to_string(),flags,prefer_float,
        ibuf:ibuf.clone(),padded:None}}

pub const PNG_16BIT:u32=1;
pub fn is_a_png(p:&mut dyn OiioProvider,mem:&[u8])->bool{p.check(mem,"png")}
pub fn load_png(p:&mut dyn OiioProvider,mem:&[u8],flags:ImBufFlags,
    cs:&mut ImFileColorSpace)->Option<ImBuf>{
    let mut config=ImageSpec::default();
    config.set("oiio:UnassociatedAlpha",Attr::Int(1));
    let ctx=ReadContext::new(mem,"png","PNG",flags);
    let out=p.read(&ctx,&config,cs).map(|(mut ib,spec)|{
        if spec.format==Some(TypeDesc::Uint16){ib.foptions_flag|=PNG_16BIT;}
        ib});
    cs.is_hdr_float=false; // 8/16-bit PNG: default byte colorspace
    out }
pub fn png_compression_level(compress:i32)->i32{
    ((compress as f32/11.1111) as i32).clamp(0,9) }
fn prepare_save_png(p:&mut dyn OiioProvider,ibuf:&ImBuf,flags:ImBufFlags)
    ->(WriteContext,ImageSpec){
    let is_16bit=ibuf.foptions_flag&PNG_16BIT!=0;
    let ctx=write_context("png",ibuf,flags,is_16bit);
    let mut spec=p.create_write_spec(&ctx,ibuf.color_mode_channels,
        if is_16bit{TypeDesc::Uint16}else{TypeDesc::Uint8});
    let unassoc=if is_16bit&&(ibuf.float_colorspace||ibuf.colorspace_is_data)
        {0}else{1};
    spec.set("oiio:UnassociatedAlpha",Attr::Int(unassoc));
    spec.set("png:compressionLevel",
        Attr::Int(png_compression_level(ibuf.foptions_compress)));
    (ctx,spec) }
pub fn save_png(p:&mut dyn OiioProvider,ibuf:&ImBuf,path:&str,
    flags:ImBufFlags)->bool{
    let (ctx,spec)=prepare_save_png(p,ibuf,flags);p.write(&ctx,&spec,path)}
pub fn save_buffer_png(p:&mut dyn OiioProvider,ibuf:&ImBuf,
    flags:ImBufFlags)->Vec<u8>{
    let (ctx,spec)=prepare_save_png(p,ibuf,flags);p.write_buffer(&ctx,&spec)}
#[cfg(test)] mod tests{use super::*;
    #[test] fn compression(){
        assert_eq!(png_compression_level(0),0);
        assert_eq!(png_compression_level(100),9);
        assert_eq!(png_compression_level(55),4);
        assert_eq!(png_compression_level(-5),0);} }
