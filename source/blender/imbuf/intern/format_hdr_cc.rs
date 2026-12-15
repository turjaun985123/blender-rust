//! Radiance HDR via OpenImageIO.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/format_hdr.cc";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written-partial: OIIO codec behind OiioProvider trait; IMB_byte_from_float is a flag on result";
pub const FILE_EXTENSIONS: &[&str] = &[".hdr"];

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

pub fn is_a_hdr(p:&mut dyn OiioProvider,mem:&[u8])->bool{p.check(mem,"hdr")}
pub fn load_hdr(p:&mut dyn OiioProvider,mem:&[u8],flags:ImBufFlags,
    cs:&mut ImFileColorSpace)->Option<ImBuf>{
    let config=ImageSpec::default();
    let mut ctx=ReadContext::new(mem,"hdr","RADHDR",flags);
    ctx.use_all_planes=true; // always 4th alpha channel
    p.read(&ctx,&config,cs).map(|(mut ib,_)|{
        if flags.contains(ImBufFlags::ALPHA_DETECT){
            ib.flags|=ImBufFlags::ALPHA_PREMUL; }
        if flags.contains(ImBufFlags::BYTE_DATA){
            // IMB_byte_from_float upstream.
            ib.has_byte=true; }
        ib}) }
fn prepare_save_hdr(p:&mut dyn OiioProvider,ibuf:&ImBuf,flags:ImBufFlags)
    ->(WriteContext,ImageSpec){
    let ctx=write_context("hdr",ibuf,flags,true);
    let spec=p.create_write_spec(&ctx,3,TypeDesc::Float);
    (ctx,spec) }
pub fn save_hdr(p:&mut dyn OiioProvider,ibuf:&ImBuf,path:&str,
    flags:ImBufFlags)->bool{
    let (ctx,spec)=prepare_save_hdr(p,ibuf,flags);p.write(&ctx,&spec,path)}
pub fn save_buffer_hdr(p:&mut dyn OiioProvider,ibuf:&ImBuf,
    flags:ImBufFlags)->Vec<u8>{
    let (ctx,spec)=prepare_save_hdr(p,ibuf,flags);p.write_buffer(&ctx,&spec)}
#[cfg(test)] mod tests{use super::*;
    struct P;impl OiioProvider for P{
        fn check(&mut self,_m:&[u8],_f:&str)->bool{true}
        fn read(&mut self,c:&ReadContext,_cfg:&ImageSpec,
            _cs:&mut ImFileColorSpace)->Option<(ImBuf,ImageSpec)>{
            assert!(c.use_all_planes);
            Some((ImBuf::default(),ImageSpec::default()))}
        fn write(&mut self,_c:&WriteContext,s:&ImageSpec,_p:&str)->bool{
            s.nchannels==3}
        fn write_buffer(&mut self,_c:&WriteContext,_s:&ImageSpec)->Vec<u8>{vec![]}}
    #[test] fn hdr(){let mut p=P;let mut cs=ImFileColorSpace::default();
        let ib=load_hdr(&mut p,b"#?",ImBufFlags::ALPHA_DETECT,&mut cs).unwrap();
        assert!(ib.flags.contains(ImBufFlags::ALPHA_PREMUL));
        assert!(save_hdr(&mut p,&ib,"x.hdr",ImBufFlags::ZERO));}}
