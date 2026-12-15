//! Rust port of `source/blender/freestyle/intern/stroke/StrokeRenderer.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/stroke/StrokeRenderer.cpp";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written-partial: GPU texture loading as name->id registry";
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)] pub enum MediumType{Opaque,Alpha,Brush}
pub type BrushTexture=(String,MediumType);
pub fn cmp_brush_texture(a:&BrushTexture,b:&BrushTexture)->std::cmp::Ordering{a.0.cmp(&b.0).then(a.1.cmp(&b.1))}
#[derive(Default,Debug)] pub struct TextureManager{pub textures:BTreeMap<BrushTexture,u32>,pub loaded:bool,pub default_id:u32,pub patterns_path:String,pub brushes_path:String}
impl TextureManager{pub fn load(&mut self){self.loaded=true;if self.default_id==0{self.default_id=self.load_brush("default",MediumType::Opaque);}}
 pub fn load_brush(&mut self,name:&str,t:MediumType)->u32{let next=self.textures.len() as u32+1;*self.textures.entry((name.into(),t)).or_insert(next)}
 pub fn get_brush_texture_index(&mut self,name:&str,t:MediumType)->u32{self.load_brush(name,t)}
 pub fn has_loaded(&self)->bool{self.loaded} pub fn get_default_texture_id(&self)->u32{self.default_id}}
pub trait StrokeRenderer{fn render_stroke_rep(&self,rep:usize);fn render_stroke_rep_basic(&self,rep:usize){self.render_stroke_rep(rep);}}
pub fn load_textures(m:&mut TextureManager)->bool{m.load();m.has_loaded()}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let mut m=TextureManager::default();assert!(load_textures(&mut m));assert_ne!(m.get_default_texture_id(),0);}}
