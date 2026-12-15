//! Generate, rescale, edit and duplicate an Image data-block.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Image.0.py";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written-partial: bpy.data.images and imbuf pixel buffers (image state logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Image{ pub name:String, pub size:(u32,u32),
    pub first_pixel:[f64;4], pub buffer_dirty:bool }
impl Image{
    pub fn new(name:&str,width:u32,height:u32)->Self{
        Self{name:name.into(),size:(width,height),first_pixel:[0.0;4],buffer_dirty:false} }
    pub fn scale(&mut self,width:u32,height:u32){ self.size=(width,height); }
    pub fn set_first_pixel(&mut self,rgba:[f64;4]){
        self.first_pixel=rgba; self.buffer_dirty=true; }
    pub fn update(&mut self){ self.buffer_dirty=false; }
    /// Copy shares size/colors at creation; later buffer edits do not propagate.
    pub fn copy(&self)->Self{ self.clone() } }
pub fn example()->(Image,Image){
    let mut src=Image::new("src",1024,102);
    src.scale(1024,720); src.set_first_pixel([0.5,0.5,0.5,0.5]); src.update();
    let mut dest=src.copy(); dest.update(); (src,dest) }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn image_flow(){ let (src,dest)=example();
        assert_eq!(src.size,(1024,720)); assert_eq!(dest.first_pixel,[0.5;4]); } }
