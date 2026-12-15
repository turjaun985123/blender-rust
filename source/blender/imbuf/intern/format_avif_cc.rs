//! AVIF (HEIF) via OpenImageIO, with encoder padding workaround.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/format_avif.cc";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written-partial: OIIO codec behind OiioProvider trait; padding workaround produces padded copy in WriteContext";
pub const FILE_EXTENSIONS: &[&str] = &[".avif"];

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

pub const AVIF_10BIT:u32=1;pub const AVIF_12BIT:u32=2;
pub const AVIF_BLOCK_SIZE:usize=64;
pub fn is_a_avif(p:&mut dyn OiioProvider,mem:&[u8])->bool{p.check(mem,"heif")}
pub fn load_avif(p:&mut dyn OiioProvider,mem:&[u8],flags:ImBufFlags,
    cs:&mut ImFileColorSpace)->Option<ImBuf>{
    let mut config=ImageSpec::default();
    config.set("oiio:UnassociatedAlpha",Attr::Int(1));
    let ctx=ReadContext::new(mem,"heif","AVIF",flags);
    let out=p.read(&ctx,&config,cs).map(|(mut ib,spec)|{
        match spec.get_int("oiio:BitsPerSample",8){
            10=>ib.foptions_flag|=AVIF_10BIT,
            12=>ib.foptions_flag|=AVIF_12BIT,_=>{} }
        ib});
    cs.is_hdr_float=false; // SDR default; CICP indicates HDR
    out }
/// Work around encoder over-read past last row when width is not a
/// multiple of 64 (8-bit path only, OIIO < 3.1.12 upstream).
pub fn padding_workaround(ibuf:&ImBuf,prefer_float:bool)->Option<Vec<u8>>{
    let use_float=prefer_float&&ibuf.has_float;
    if use_float||ibuf.x%AVIF_BLOCK_SIZE==0{return None;}
    let row_bytes=ibuf.x*4;
    let size_orig=ibuf.y*row_bytes;
    let mut padded=vec![0u8;size_orig+AVIF_BLOCK_SIZE*4];
    let n=size_orig.min(ibuf.byte_data.len());
    padded[..n].copy_from_slice(&ibuf.byte_data[..n]);
    Some(padded) }
fn prepare_save_avif(p:&mut dyn OiioProvider,ibuf:&ImBuf,flags:ImBufFlags,
    oiio_needs_padding_workaround:bool)->(WriteContext,ImageSpec){
    let bits=if ibuf.foptions_flag&AVIF_10BIT!=0{10}
        else if ibuf.foptions_flag&AVIF_12BIT!=0{12}else{8};
    let use_float=bits>8;
    let mut channels=ibuf.color_mode_channels;
    if channels==2{channels=4;}
    let mut ctx=write_context("heif",ibuf,flags,use_float);
    if oiio_needs_padding_workaround{
        ctx.padded=padding_workaround(ibuf,use_float); }
    let mut spec=p.create_write_spec(&ctx,channels,
        if use_float{TypeDesc::Uint16}else{TypeDesc::Uint8});
    let unassoc=if use_float&&(ibuf.float_colorspace
        ||ibuf.colorspace_is_data){0}else{1};
    spec.set("oiio:UnassociatedAlpha",Attr::Int(unassoc));
    spec.set("Compression",Attr::String(
        format!("avif:{}",ibuf.foptions_quality as i32)));
    spec.set("oiio:BitsPerSample",Attr::Int(bits));
    (ctx,spec) }
pub fn save_avif(p:&mut dyn OiioProvider,ibuf:&ImBuf,path:&str,
    flags:ImBufFlags,oiio_needs_padding_workaround:bool)->bool{
    let (ctx,spec)=prepare_save_avif(p,ibuf,flags,
        oiio_needs_padding_workaround);
    p.write(&ctx,&spec,path)}
pub fn save_buffer_avif(p:&mut dyn OiioProvider,ibuf:&ImBuf,
    flags:ImBufFlags,oiio_needs_padding_workaround:bool)->Vec<u8>{
    let (ctx,spec)=prepare_save_avif(p,ibuf,flags,
        oiio_needs_padding_workaround);
    p.write_buffer(&ctx,&spec)}
#[cfg(test)] mod tests{use super::*;
    #[test] fn padding(){
        let ib=ImBuf{x:65,y:2,byte_data:vec![7;65*2*4],..Default::default()};
        let padded=padding_workaround(&ib,false).unwrap();
        assert_eq!(padded.len(),65*2*4+256);
        let aligned=ImBuf{x:64,y:2,byte_data:vec![0;64*2*4],
            ..Default::default()};
        assert!(padding_workaround(&aligned,false).is_none());} }
