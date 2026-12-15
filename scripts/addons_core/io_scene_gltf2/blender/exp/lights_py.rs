//! Gathering KHR_lights_punctual lights.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/lights.py";
pub const ORIGINAL_LINES: u32 = 236;
pub const STATUS: &str = "written-partial: bpy lamp/node-tree (Cycles emission, light falloff) lookup omitted; color/intensity math implemented";

use std::f64::consts::PI;
pub const PBR_WATTS_TO_LUMENS: f64 = 683.0;
#[derive(Debug, Clone, PartialEq)]
pub struct BlenderLamp { pub name:String, pub lamp_type:String, pub color:[f64;3],
    pub energy:f64, pub exposure:f64, pub normalize:bool, pub area:f64,
    pub use_temperature:bool, pub temperature_color:[f64;3],
    pub use_custom_distance:bool, pub cutoff_distance:f64,
    pub spot_size:f64, pub spot_blend:f64 }
#[derive(Debug, Clone, PartialEq)]
pub struct PunctualLight { pub name:String, pub light_type:String, pub color:[f64;3],
    pub intensity:f64, pub range:Option<f64>, pub spot:Option<(f64,f64)>,
    pub pointer_paths:Vec<(&'static str,&'static str,usize)> }
pub fn gather_type(lamp_type:&str) -> Option<&'static str> {
    match lamp_type { "SUN"=>Some("directional"), "POINT"=>Some("point"),
        "SPOT"=>Some("spot"), _=>None } }
pub fn filter_lights_punctual(lamp_type:&str) -> bool {
    !matches!(lamp_type,"HEMI"|"AREA") && gather_type(lamp_type).is_some() }
pub fn gather_color(lamp:&BlenderLamp, emission_color:Option<[f64;3]>, eevee:bool) -> [f64;3] {
    let e=if eevee {None} else {emission_color}.unwrap_or([1.0;3]);
    let mut c=[lamp.color[0]*e[0],lamp.color[1]*e[1],lamp.color[2]*e[2]];
    if lamp.use_temperature {
        for i in 0..3 { c[i]*=lamp.temperature_color[i]; } }
    c }
/// Intensity: emission strength (Cycles falloff divides by 4pi) times
/// lamp energy (area-scaled when not normalized), then RAW/SPEC/COMPAT
/// conversion and exposure.
pub fn gather_intensity(lamp:&BlenderLamp, emission_strength:Option<f64>,
        quadratic_falloff:bool, eevee:bool, lighting_mode:&str) -> Result<f64,String> {
    let mut strength=if eevee {1.0} else {match emission_strength {
        Some(s) if lamp.lamp_type!="SUN" && quadratic_falloff => {
            let mut v=s/(PI*4.0);
            if !lamp.normalize { v*=lamp.area; } v }
        Some(s) if lamp.lamp_type=="SUN" => s,
        Some(_) => 1.0,
        None => 1.0 }};
    let mut energy=lamp.energy;
    if !lamp.normalize { energy*=lamp.area; }
    strength*=energy;
    let exposure=2f64.powf(lamp.exposure);
    if lighting_mode=="RAW" { return Ok(strength*exposure); }
    let mut luminous=if lamp.lamp_type=="SUN" {strength} else {strength/(4.0*PI)};
    match lighting_mode { "SPEC"=>luminous*=PBR_WATTS_TO_LUMENS,
        "COMPAT"=>{}, other=>return Err(other.to_string()) }
    Ok(luminous*exposure) }
pub fn gather_range(lamp:&BlenderLamp) -> Option<f64> {
    if lamp.use_custom_distance {Some(lamp.cutoff_distance)} else {None} }
pub fn gather_spot(lamp:&BlenderLamp) -> Option<(f64,f64)> {
    if lamp.lamp_type!="SPOT" { return None; }
    let outer=lamp.spot_size*0.5;
    Some((outer-outer*lamp.spot_blend,outer)) }
pub fn gather_lights_punctual(lamp:&BlenderLamp, emission_color:Option<[f64;3]>,
        emission_strength:Option<f64>, quadratic_falloff:bool, eevee:bool,
        lighting_mode:&str) -> Option<PunctualLight> {
    if !filter_lights_punctual(&lamp.lamp_type) { return None; }
    Some(PunctualLight{name:lamp.name.clone(),
        light_type:gather_type(&lamp.lamp_type)?.into(),
        color:gather_color(lamp,emission_color,eevee),
        intensity:gather_intensity(lamp,emission_strength,quadratic_falloff,eevee,lighting_mode).ok()?,
        range:gather_range(lamp), spot:gather_spot(lamp),
        pointer_paths:vec![
            ("color","/extensions/KHR_lights_punctual/lights/XXX/color",3),
            ("energy","/extensions/KHR_lights_punctual/lights/XXX/intensity",1),
            ("cutoff_distance","/extensions/KHR_lights_punctual/lights/XXX/range",1)]}) }
pub fn gather_name(lamp:&BlenderLamp) -> &str { &lamp.name }
pub fn gather_extensions() -> Option<String> { None }
pub fn gather_extras(enabled:bool, extras:Option<String>) -> Option<String> {
    if enabled {extras} else {None} }
#[cfg(test)]
mod tests { use super::*;
    fn lamp(t:&str)->BlenderLamp{BlenderLamp{name:"L".into(),lamp_type:t.into(),color:[1.0;3],
        energy:100.0,exposure:0.0,normalize:true,area:1.0,use_temperature:false,
        temperature_color:[1.0;3],use_custom_distance:false,cutoff_distance:0.0,
        spot_size:1.0,spot_blend:0.0}}
    #[test] fn intensity_modes() {
        let p=lamp("POINT");
        assert!((gather_intensity(&p,None,false,false,"RAW").unwrap()-100.0).abs()<1e-9);
        assert!((gather_intensity(&p,None,false,false,"COMPAT").unwrap()
            -100.0/(4.0*PI)).abs()<1e-9);
        assert!(gather_lights_punctual(&lamp("AREA"),None,None,false,false,"RAW").is_none());
    } }

