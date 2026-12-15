// OIIO read/write contexts and entry-point declarations.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/oiio/openimageio_support.hh";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written-partial: OIIO ImageSpec/image_span represented by ImageSpec/ImageSpan structs; codec calls behind provider trait in support_cc";
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TypeDesc{Uint8,Uint16,Half,Float}
impl TypeDesc{ pub fn base_size(self)->usize{
    match self{Self::Uint8=>1,Self::Uint16|Self::Half=>2,Self::Float=>4} } }
#[derive(Clone,Debug,PartialEq)]
pub enum AttributeValue{Int(i32),Float(f32),String(String),Int4([i32;4]),Bytes(Vec<u8>)}
impl Default for AttributeValue{ fn default()->Self{Self::Int(0)} }
#[derive(Clone,Debug)]
pub struct ImageSpec{
    pub width:usize,pub height:usize,pub depth:usize,pub nchannels:usize,
    pub format:TypeDesc,pub alpha_channel:i32,
    pub channel_names:Vec<String>,
    pub attributes:BTreeMap<String,AttributeValue>,
    pub extra_attribs:Vec<(String,String)>,
}
impl Default for ImageSpec{
    fn default()->Self{Self{width:0,height:0,depth:1,nchannels:0,
        format:TypeDesc::Uint8,alpha_channel:-1,channel_names:Vec::new(),
        attributes:BTreeMap::new(),extra_attribs:Vec::new()}} }
impl ImageSpec{
    pub fn new(width:usize,height:usize,nchannels:usize,format:TypeDesc)->Self{
        Self{width,height,nchannels,format,..Default::default()} }
    pub fn set_attribute(&mut self,name:&str,v:AttributeValue){
        self.attributes.insert(name.to_string(),v); }
    pub fn get_int_attribute(&self,name:&str,default:i32)->i32{
        match self.attributes.get(name){Some(AttributeValue::Int(v))=>*v,_=>default} }
    pub fn get_float_attribute(&self,name:&str,default:f32)->f32{
        match self.attributes.get(name){Some(AttributeValue::Float(v))=>*v,_=>default} }
    pub fn get_string_attribute(&self,name:&str,default:&str)->String{
        match self.attributes.get(name){
            Some(AttributeValue::String(v))=>v.clone(),_=>default.to_string()} }
    pub fn cicp(&self)->Option<[i32;4]>{
        match self.attributes.get("CICP"){
            Some(AttributeValue::Int4(v))=>Some(*v),_=>None} }
}
/// Strided view description (negative y-stride = bottom-up ImBuf rows).
#[derive(Clone,Copy,Debug,Default)]
pub struct ImageSpan{
    pub offset:usize,pub nchannels:usize,pub width:usize,pub height:usize,
    pub depth:usize,pub chan_stride:isize,pub x_stride:isize,
    pub y_stride:isize,pub z_stride:isize,pub chan_size:usize,
}
#[derive(Clone,Debug,Default)]
pub struct ImFileColorSpace{
    pub is_hdr_float:bool,pub metadata_colorspace:String}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct ImBufFlags(pub u32);
impl ImBufFlags{
    pub const ZERO:Self=Self(0);
    pub const BYTE_DATA:Self=Self(1<<0);
    pub const FLOAT_DATA:Self=Self(1<<1);
    pub const TEST:Self=Self(1<<2);
    pub const METADATA:Self=Self(1<<3);
    pub const ALPHA_DETECT:Self=Self(1<<4);
    pub const ALPHA_PREMUL:Self=Self(1<<5);
    pub const ALPHA_IGNORE:Self=Self(1<<6);
    pub const ALPHA_CHANNEL_PACKED:Self=Self(1<<7);
    pub const NO_COLORSPACE_CONVERT:Self=Self(1<<8);
    pub const UNINITIALIZED_PIXELS:Self=Self(1<<9);
    pub const POOL_PIXELS:Self=Self(1<<10);
    pub fn contains(self,o:Self)->bool{self.0&o.0==o.0}
}
impl std::ops::BitOr for ImBufFlags{
    type Output=Self; fn bitor(self,o:Self)->Self{Self(self.0|o.0)} }
impl std::ops::BitAnd for ImBufFlags{
    type Output=Self; fn bitand(self,o:Self)->Self{Self(self.0&o.0)} }
impl std::ops::BitOrAssign for ImBufFlags{
    fn bitor_assign(&mut self,o:Self){self.0|=o.0;} }
#[derive(Clone,Debug)]
pub struct ReadContext<'a>{
    pub mem:&'a [u8],pub file_format:&'a str,pub file_type:i32,
    pub flags:ImBufFlags,
    pub use_all_planes:bool,pub use_metadata_colorspace:bool,
}
impl<'a> ReadContext<'a>{
    pub fn new(mem:&'a [u8],file_format:&'a str,file_type:i32,flags:ImBufFlags)->Self{
        Self{mem,file_format,file_type,flags,
            use_all_planes:false,use_metadata_colorspace:false} } }
#[derive(Clone,Debug)]
pub struct WriteContext{
    pub file_format:String,pub flags:ImBufFlags,
    pub mem_span:ImageSpan,pub mem_spec:ImageSpec,
    pub width:usize,pub height:usize,
    pub ppm:[f64;2],
    pub metadata:Vec<(String,String)>,
    pub colorspace:Option<String>,
    pub byte_data:Option<Vec<u8>>,pub float_data:Option<Vec<f32>>,
    pub mem_channels:usize,
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn spec(){
        let mut s=ImageSpec::new(4,2,4,TypeDesc::Uint16);
        assert_eq!(s.format.base_size(),2);
        s.set_attribute("oiio:BitsPerSample",AttributeValue::Int(10));
        assert_eq!(s.get_int_attribute("oiio:BitsPerSample",8),10);
        assert!(ImBufFlags::BYTE_DATA.contains(ImBufFlags::BYTE_DATA)); } }
