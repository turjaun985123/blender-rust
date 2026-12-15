//! Targa via OpenImageIO.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/format_targa.cc";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: OIIO codec behind OiioProvider trait";
pub const FILE_EXTENSIONS: &[&str] = &[".tga", ".tpic"];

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

pub const RAWTGA:u32=1;
pub fn is_a_tga(p:&mut dyn OiioProvider,mem:&[u8])->bool{p.check(mem,"tga")}
pub fn load_tga(p:&mut dyn OiioProvider,mem:&[u8],flags:ImBufFlags,
    cs:&mut ImFileColorSpace)->Option<ImBuf>{
    let mut config=ImageSpec::default();
    config.set("oiio:UnassociatedAlpha",Attr::Int(1));
    let ctx=ReadContext::new(mem,"tga","TGA",flags);
    p.read(&ctx,&config,cs).map(|(ib,_)|ib) }
fn prepare_save_tga(p:&mut dyn OiioProvider,ibuf:&ImBuf,flags:ImBufFlags)
    ->(WriteContext,ImageSpec){
    let ctx=write_context("tga",ibuf,flags,false);
    let mut spec=p.create_write_spec(&ctx,ibuf.color_mode_channels,
        TypeDesc::Uint8);
    spec.set("oiio:UnassociatedAlpha",Attr::Int(1));
    spec.set("compression",Attr::String(
        if ibuf.foptions_flag&RAWTGA!=0{"none".into()}else{"rle".into()}));
    (ctx,spec) }
pub fn save_tga(p:&mut dyn OiioProvider,ibuf:&ImBuf,path:&str,
    flags:ImBufFlags)->bool{
    let (ctx,spec)=prepare_save_tga(p,ibuf,flags);p.write(&ctx,&spec,path)}
pub fn save_buffer_tga(p:&mut dyn OiioProvider,ibuf:&ImBuf,
    flags:ImBufFlags)->Vec<u8>{
    let (ctx,spec)=prepare_save_tga(p,ibuf,flags);p.write_buffer(&ctx,&spec)}
#[cfg(test)] mod tests{use super::*;
    struct P;impl OiioProvider for P{
        fn check(&mut self,_m:&[u8],_f:&str)->bool{false}
        fn read(&mut self,_c:&ReadContext,_cfg:&ImageSpec,
            _cs:&mut ImFileColorSpace)->Option<(ImBuf,ImageSpec)>{None}
        fn write(&mut self,_c:&WriteContext,_s:&ImageSpec,_p:&str)->bool{true}
        fn write_buffer(&mut self,_c:&WriteContext,s:&ImageSpec)->Vec<u8>{
            s.get_string("compression").into_bytes()}}
    #[test] fn tga(){let mut p=P;
        let ib=ImBuf{color_mode_channels:4,..Default::default()};
        assert_eq!(save_buffer_tga(&mut p,&ib,ImBufFlags::ZERO),b"rle");
        let raw=ImBuf{foptions_flag:RAWTGA,..ib};
        assert_eq!(save_buffer_tga(&mut p,&raw,ImBufFlags::ZERO),b"none");}}
