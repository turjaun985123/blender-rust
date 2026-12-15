//! Encoding export images from channel-fill instructions.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/material/encode_image.py";
pub const ORIGINAL_LINES: u32 = 541;
pub const STATUS: &str = "written-partial: bpy image save/pixels, UDIM tile files and KTX2 encoding omitted; channel-fill plan and pixel composition implemented";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel { R, G, B, A }
impl Channel { pub fn index(&self)->usize{match self{Self::R=>0,Self::G=>1,Self::B=>2,Self::A=>3}} }
#[derive(Debug, Clone, PartialEq)]
pub enum Fill { Image{image:String,src_chan:usize},
    ImageTile{image:String,tile:u32,src_chan:usize},
    ImageRgb2Bw{image:String}, ImageRgb2BwTile{image:String,tile:u32},
    White, With(f64), Data(Vec<f64>) }
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExportImage { pub fills:[Option<Fill>;4], pub is_data:bool,
    pub original:Option<String>, pub width:usize, pub height:usize }
pub fn rgb2bw(rgb:[f64;3])->f64{0.2989*rgb[0]+0.587*rgb[1]+0.114*rgb[2]}
impl ExportImage {
    pub fn new(width:usize,height:usize)->Self{
        Self{width,height,..Default::default()}}
    pub fn set_is_data(&mut self,is_data:bool){self.is_data=is_data;}
    pub fn from_blender_image(image:&str,width:usize,height:usize)->Self{
        let mut e=Self::new(width,height);e.original=Some(image.into());
        for (i,f) in e.fills.iter_mut().enumerate(){
            *f=Some(Fill::Image{image:image.into(),src_chan:i});} e}
    pub fn fill_image(&mut self,image:&str,dst:Channel,src_chan:usize){
        self.fills[dst.index()]=Some(Fill::Image{image:image.into(),src_chan});}
    pub fn fill_image_tile(&mut self,image:&str,tile:u32,dst:Channel,src_chan:usize){
        self.fills[dst.index()]=Some(Fill::ImageTile{image:image.into(),tile,src_chan});}
    pub fn fill_image_bw(&mut self,image:&str,dst:Channel){
        self.fills[dst.index()]=Some(Fill::ImageRgb2Bw{image:image.into()});}
    pub fn fill_image_bw_tile(&mut self,image:&str,tile:u32,dst:Channel){
        self.fills[dst.index()]=Some(Fill::ImageRgb2BwTile{image:image.into(),tile});}
    pub fn store_data(&mut self,dst:Channel,data:Vec<f64>){
        self.fills[dst.index()]=Some(Fill::Data(data));}
    pub fn fill_white(&mut self,dst:Channel){self.fills[dst.index()]=Some(Fill::White);}
    pub fn fill_with(&mut self,dst:Channel,value:f64){
        self.fills[dst.index()]=Some(Fill::With(value));}
    pub fn is_filled(&self,chan:Channel)->bool{self.fills[chan.index()].is_some()}
    pub fn empty(&self)->bool{self.fills.iter().all(|f|f.is_none())}
    /// Happy path: a single original image filling RGBA in order can be
    /// encoded directly without pixel composition.
    pub fn on_happy_path(&self)->bool{
        match &self.original{None=>false,Some(orig)=>
            self.fills.iter().enumerate().all(|(i,f)|matches!(f,
                Some(Fill::Image{image,src_chan}) if image==orig&&*src_chan==i))}}
    pub fn on_happy_path_udim(&self)->bool{
        self.fills.iter().all(|f|matches!(f,Some(Fill::ImageTile{..})))}
    /// Compose RGBA pixels from per-image pixel buffers (row-major,
    /// 4 components). Unfilled channels default to 0, alpha to 1.
    pub fn compose(&self,images:&std::collections::HashMap<String,Vec<[f64;4]>>)
            ->Vec<[f64;4]>{
        let n=self.width*self.height;
        let mut out=vec![[0.0,0.0,0.0,1.0];n];
        for (dst,fill) in self.fills.iter().enumerate(){
            let Some(fill)=fill else{continue};
            for i in 0..n{
                out[i][dst]=match fill{
                    Fill::White=>1.0,
                    Fill::With(v)=>*v,
                    Fill::Data(d)=>d.get(i).copied().unwrap_or(0.0),
                    Fill::Image{image,src_chan}|Fill::ImageTile{image,src_chan,..}=>
                        images.get(image).and_then(|p|p.get(i))
                            .map(|px|px[*src_chan]).unwrap_or(0.0),
                    Fill::ImageRgb2Bw{image}|Fill::ImageRgb2BwTile{image,..}=>
                        images.get(image).and_then(|p|p.get(i))
                            .map(|px|rgb2bw([px[0],px[1],px[2]])).unwrap_or(0.0),
                };}}
        out}
    pub fn encode_plan(&self,mime_type:&str)->EncodePlan{
        EncodePlan{mime_type:mime_type.into(),happy:self.on_happy_path(),
            udim:self.on_happy_path_udim(),is_data:self.is_data,
            format:match mime_type{"image/jpeg"=>"JPEG","image/webp"=>"WEBP",
                "image/ktx2"=>"KTX2",_=>"PNG"}.into()}}
}
#[derive(Debug,Clone,PartialEq)]
pub struct EncodePlan{pub mime_type:String,pub happy:bool,pub udim:bool,
    pub is_data:bool,pub format:String}
pub const TMP_IMAGE_NAME:&str="##gltf-export:tmp-image##";
/// Guard collecting temp image names for cleanup.
#[derive(Debug,Default)]
pub struct TmpImageGuard{pub names:Vec<String>}
impl TmpImageGuard{
    pub fn make_temp_image_copy(&mut self,src:&str)->String{
        let name=format!("{TMP_IMAGE_NAME}{src}");
        self.names.push(name.clone());name}
    pub fn cleanup(&mut self)->Vec<String>{std::mem::take(&mut self.names)}}
pub fn mime_for_format(format:&str)->&'static str{
    match format{"JPEG"=>"image/jpeg","WEBP"=>"image/webp",
        "KTX2"=>"image/ktx2",_=>"image/png"}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn compose_and_happy(){
  let mut e=ExportImage::from_blender_image("img",1,1);
  assert!(e.on_happy_path());
  e.fill_white(Channel::G);
  let mut imgs=std::collections::HashMap::new();
  imgs.insert("img".to_string(),vec![[0.1,0.2,0.3,0.4]]);
  assert_eq!(e.compose(&imgs),vec![[0.1,1.0,0.3,0.4]]);
  assert_eq!(mime_for_format("JPEG"),"image/jpeg");}}

