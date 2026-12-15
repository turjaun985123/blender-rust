//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_light.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA Light fields and depsgraph evaluation; power/color/area derived from modelled fields.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_light.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum LightType { Point, Sun, Spot, Area }
/// Modelled subset of DNA `Light` used by this header's queries.
#[derive(Clone,Debug)]
pub struct Light { pub name:String, pub light_type:LightType, pub energy:f32, pub color:[f32;3],
    pub area_size:[f32;2], pub use_custom_distance:bool, pub cutoff_distance:f32 }
impl Default for Light { fn default()->Self{ Self{ name:String::new(), light_type:LightType::Point,
    energy:1000.0, color:[1.0;3], area_size:[1.0,1.0], use_custom_distance:false, cutoff_distance:0.0 } } }
/// `BKE_light_add`: a new light with upstream-style defaults, named.
pub fn bke_light_add(name:&str)->Light{ Light{ name:name.to_string(), ..Default::default() } }
/// `BKE_light_eval`: clamp evaluated values into valid ranges.
pub fn bke_light_eval(light:&mut Light){ light.energy=light.energy.max(0.0);
    for c in &mut light.color{ *c=c.clamp(0.0,1.0); }
    for s in &mut light.area_size{ *s=s.max(0.0); } }
pub fn bke_light_power(light:&Light)->f32{ light.energy }
pub fn bke_light_color(light:&Light)->[f32;3]{ light.color }
/// `BKE_light_area`: emitting area; non-area lights report zero, area
/// lights scale by the object-to-world basis column lengths.
pub fn bke_light_area(light:&Light, object_to_world:&[[f32;4];4])->f32{
    if light.light_type!=LightType::Area { return 0.0; }
    let col=|j:usize| (object_to_world[0][j].powi(2)+object_to_world[1][j].powi(2)+object_to_world[2][j].powi(2)).sqrt();
    light.area_size[0]*col(0) * light.area_size[1]*col(1) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn area_and_eval(){ let mut l=bke_light_add("Key"); l.light_type=LightType::Area;
        l.area_size=[2.0,3.0]; l.color=[2.0,-1.0,0.5]; bke_light_eval(&mut l);
        assert_eq!(bke_light_color(&l),[1.0,0.0,0.5]);
        let ident=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        assert_eq!(bke_light_area(&l,&ident),6.0);
        l.light_type=LightType::Point; assert_eq!(bke_light_area(&l,&ident),0.0); } }
