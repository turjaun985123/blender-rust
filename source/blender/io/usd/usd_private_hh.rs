//! Rust equivalent of upstream `source/blender/io/usd/usd_private.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/usd_private.hh";
pub const ORIGINAL_LINES: u32 = 54;
pub const STATUS: &str = "written-partial: pxr stage export and world shader-node evaluation omitted; image-cache path/color and dome-light result model implemented";

#[derive(Clone,Debug,PartialEq)]
pub struct WorldToDomeLight{pub image:Option<String>,pub transform:[[f64;4];4],pub mult_found:bool,pub color_mult:[f32;4],pub color_found:bool,pub intensity:f32,pub color:[f32;4]}
impl Default for WorldToDomeLight{fn default()->Self{let mut t=[[0.;4];4];for i in 0..4{t[i][i]=1.;}Self{image:None,transform:t,mult_found:false,color_mult:[0.;4],color_found:false,intensity:0.,color:[0.;4]}}}
pub fn image_cache_file_path(temp_dir:&str)->String{format!("{}/usd_image_cache",temp_dir.trim_end_matches('/'))}
pub fn get_image_cache_file(temp_dir:&str,file_name:&str,_mkdir:bool)->String{format!("{}/{}",image_cache_file_path(temp_dir),file_name)}
/// Cache file name encoding a constant color (hex RGBA).
pub fn cache_image_color(color:[f32;4])->String{
 let b=|v:f32|(v.clamp(0.,1.)*255.).round() as u8;
 format!("color_{:02x}{:02x}{:02x}{:02x}.png",b(color[0]),b(color[1]),b(color[2]),b(color[3]))}
/// Fixed-color world becomes a dome light with that color/intensity;
/// an image world keeps the image and optional color multiplier.
pub fn world_material_to_dome_light(image:Option<String>,color:Option<[f32;4]>,strength:f32)->WorldToDomeLight{
 let mut r=WorldToDomeLight::default();
 match image{Some(img)=>{r.image=Some(img);if let Some(c)=color{r.mult_found=true;r.color_mult=c;}}
 None=>{if let Some(c)=color{r.color_found=true;r.color=c;r.intensity=strength;}}}
 r}
#[cfg(test)]mod tests{use super::*;
#[test]fn color_name(){assert_eq!(cache_image_color([1.,0.,0.,1.]),"color_ff0000ff.png");}
#[test]fn dome(){let r=world_material_to_dome_light(None,Some([0.5,0.5,0.5,1.]),2.);assert!(r.color_found);assert_eq!(r.intensity,2.);}
}
