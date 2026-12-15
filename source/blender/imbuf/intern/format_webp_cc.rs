//! WebP via OpenImageIO; thumbnails via libwebp scaled decode.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/format_webp.cc";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written-partial: OIIO codec and libwebp thumbnail decode behind provider traits; thumbnail scaling math ported";
pub const FILE_EXTENSIONS: &[&str] = &[".webp"];
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ImBufFlags(pub u32);
impl ImBufFlags{pub const ZERO:Self=Self(0);}
#[derive(Clone,Debug,Default)]
pub struct ImBuf{pub x:usize,pub y:usize,pub color_mode_channels:usize,
    pub foptions_quality:f32,pub byte_data:Vec<u8>}
#[derive(Clone,Debug,Default)]
pub struct ImFileColorSpace{pub is_hdr_float:bool}
#[derive(Clone,Debug,Default)]
pub struct ImageSpec{pub nchannels:usize,
    pub attributes:Vec<(String,String)>}
impl ImageSpec{pub fn set(&mut self,n:&str,v:String){
    self.attributes.retain(|(k,_)|k!=n);
    self.attributes.push((n.to_string(),v));}}
pub trait OiioProvider{
    fn check(&mut self,mem:&[u8],format:&str)->bool;
    fn read(&mut self,mem:&[u8],flags:ImBufFlags,
        config:&ImageSpec)->Option<ImBuf>;
    fn write(&mut self,ibuf:&ImBuf,spec:&ImageSpec,path:&str)->bool;
    fn write_buffer(&mut self,ibuf:&ImBuf,spec:&ImageSpec)->Vec<u8>;
}
pub fn is_a_webp(p:&mut dyn OiioProvider,mem:&[u8])->bool{p.check(mem,"webp")}
pub fn load_webp(p:&mut dyn OiioProvider,mem:&[u8],flags:ImBufFlags,
    cs:&mut ImFileColorSpace)->Option<ImBuf>{
    let mut config=ImageSpec::default();
    config.set("oiio:UnassociatedAlpha","1".into());
    let out=p.read(mem,flags,&config);
    cs.is_hdr_float=false;
    out }
/// libwebp decoder configuration used for thumbnails.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct WebPThumbConfig{
    pub no_fancy_upsampling:bool,pub use_scaling:bool,
    pub scaled_width:usize,pub scaled_height:usize,
    pub bypass_filtering:bool,pub use_threads:bool,pub flip:bool,
    pub stride:usize,pub output_size:usize}
pub fn thumb_config(src_w:usize,src_h:usize,max_thumb_size:usize)
    ->Option<(usize,usize,WebPThumbConfig)>{
    if src_w==0||src_h==0{return None;}
    let scale=max_thumb_size as f32/src_w.max(src_h) as f32;
    let dest_w=((src_w as f32*scale) as usize).max(1);
    let dest_h=((src_h as f32*scale) as usize).max(1);
    Some((dest_w,dest_h,WebPThumbConfig{
        no_fancy_upsampling:true,use_scaling:true,
        scaled_width:dest_w,scaled_height:dest_h,
        bypass_filtering:true,use_threads:false,flip:true,
        stride:4*dest_w,output_size:4*dest_w*dest_h})) }
pub trait WebPDecoder{
    fn features(&mut self,data:&[u8])->Option<(usize,usize)>;
    fn decode_rgba(&mut self,data:&[u8],config:&WebPThumbConfig)
        ->Option<Vec<u8>>;
}
pub fn load_filepath_thumbnail_webp(decoder:&mut dyn WebPDecoder,
    data:&[u8],max_thumb_size:usize)
    ->Option<(ImBuf,usize,usize)>{
    let (w,h)=decoder.features(data)?;
    let (dest_w,dest_h,config)=thumb_config(w,h,max_thumb_size)?;
    let pixels=decoder.decode_rgba(data,&config)?;
    if pixels.len()<config.output_size{return None;}
    Some((ImBuf{x:dest_w,y:dest_h,color_mode_channels:4,
        foptions_quality:0.0,byte_data:pixels},w,h)) }
fn prepare_save_webp(ibuf:&ImBuf)->ImageSpec{
    let mut channels=ibuf.color_mode_channels;
    if channels==2{channels=4;} // no gray+alpha writes
    let mut spec=ImageSpec{nchannels:channels,attributes:Vec::new()};
    spec.set("oiio:UnassociatedAlpha","1".into());
    spec.set("webp:method","4".into()); // historical quality/speed trade-off
    if ibuf.foptions_quality==100.0{
        spec.set("compression","lossless:70".into());
    } else {
        spec.set("compression",format!("webp:{}",ibuf.foptions_quality)); }
    spec }
pub fn save_webp(p:&mut dyn OiioProvider,ibuf:&ImBuf,path:&str)->bool{
    p.write(ibuf,&prepare_save_webp(ibuf),path)}
pub fn save_buffer_webp(p:&mut dyn OiioProvider,ibuf:&ImBuf)->Vec<u8>{
    p.write_buffer(ibuf,&prepare_save_webp(ibuf))}
#[cfg(test)] mod tests{use super::*;
    #[test] fn thumb(){
        let (w,h,c)=thumb_config(400,200,100).unwrap();
        assert_eq!((w,h),(100,50));
        assert!(c.flip&&c.use_scaling&&!c.use_threads);
        assert_eq!(c.stride,400);
        let ib=ImBuf{color_mode_channels:2,foptions_quality:100.0,
            ..Default::default()};
        let spec=prepare_save_webp(&ib);
        assert_eq!(spec.nchannels,4);
        assert!(spec.attributes.contains(
            &("compression".into(),"lossless:70".into())));} }
