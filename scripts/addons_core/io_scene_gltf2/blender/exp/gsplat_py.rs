//! Gaussian-splat spherical-harmonics conversion (Z-up to Y-up).
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/gsplat.py";
pub const ORIGINAL_LINES: u32 = 190;
pub const STATUS: &str = "written-partial: bpy point-cloud attribute extraction omitted; SH conversion and detection implemented";

use std::collections::HashMap;
pub type Coef = Vec<[f32;3]>;
fn map3(a:&Coef,b:&Coef,f:impl Fn(f32,f32)->f32) -> Coef {
    a.iter().zip(b).map(|(x,y)| [f(x[0],y[0]),f(x[1],y[1]),f(x[2],y[2])]).collect() }
fn neg(a:&Coef) -> Coef { a.iter().map(|x| [-x[0],-x[1],-x[2]]).collect() }
fn scale(a:&Coef,s:f32) -> Coef { a.iter().map(|x| [x[0]*s,x[1]*s,x[2]*s]).collect() }
pub fn convert_sh_d1_batch(c0:&Coef,c1:&Coef,c2:&Coef) -> (Coef,Coef,Coef) {
    (neg(c1), c0.clone(), c2.clone()) }
pub fn convert_sh_d2_batch(c0:&Coef,c1:&Coef,c2:&Coef,c3:&Coef,c4:&Coef)
        -> (Coef,Coef,Coef,Coef,Coef) {
    let s=(3.0f32).sqrt()/2.0;
    (neg(c3), neg(c1),
     map3(&scale(c2,-0.5),&scale(c4,-s),|a,b|a+b),
     c0.clone(),
     map3(&scale(c2,-s),&scale(c4,0.5),|a,b|a+b)) }
pub fn convert_sh_d3_batch(c:&[Coef;7]) -> [Coef;7] {
    let (s6,s10,s15)=((6.0f32).sqrt()/4.0,(10.0f32).sqrt()/4.0,(15.0f32).sqrt()/4.0);
    let mix=|a:&Coef,sa:f32,b:&Coef,sb:f32| map3(&scale(a,sa),&scale(b,sb),|x,y|x+y);
    [mix(&c[3],s10,&c[5],-s6), neg(&c[1]), mix(&c[3],s6,&c[5],s10),
     mix(&c[2],-s6,&c[0],-s10), mix(&c[4],-0.25,&c[6],-s15),
     mix(&c[2],-s10,&c[0],s6), mix(&c[4],-s15,&c[6],0.25)] }
/// Detect SH order from attribute name -> data_type map.
pub fn detect_sh_order(attrs:&HashMap<String,String>) -> Option<u32> {
    if !attrs.contains_key("position") { return None; }
    if attrs.get("rotation").map(|s|s.as_str())!=Some("QUATERNION") { return None; }
    if attrs.get("scale").map(|s|s.as_str())!=Some("FLOAT_VECTOR") { return None; }
    if attrs.get("radiance:base").map(|s|s.as_str())!=Some("FLOAT4") { return None; }
    let mut max_index:i64=-1;
    for name in attrs.keys() {
        if let Some(rest)=name.strip_prefix("radiance:sh_") {
            if let Ok(i)=rest.parse::<i64>() { max_index=max_index.max(i); } } }
    let order=match max_index { -1=>0, 2=>1, 7=>2, 14=>3, _=>return None };
    if order>0 {
        for i in 0..((order+1)*(order+1)-1) {
            if attrs.get(&format!("radiance:sh_{i}")).map(|s|s.as_str())
                !=Some("FLOAT_VECTOR") { return None; } } }
    Some(order) }
/// Split radiance:base rows into opacity (4th channel) and degree-0 coef.
pub fn split_radiance_base(rows:&[[f32;4]]) -> (Vec<f32>,Coef) {
    (rows.iter().map(|r| r[3]).collect(),
     rows.iter().map(|r| [r[0],r[1],r[2]]).collect()) }
pub fn sh_attribute_name(index:u32) -> String {
    let degree=((index+1) as f64).sqrt() as u32;
    let coef=index-degree*degree+1;
    format!("KHR_gaussian_splatting:SH_DEGREE_{degree}_COEF_{coef}") }
pub const BASE_ATTRIBUTES: &[&str] = &["KHR_gaussian_splatting:ROTATION",
    "KHR_gaussian_splatting:SCALE","KHR_gaussian_splatting:OPACITY",
    "KHR_gaussian_splatting:SH_DEGREE_0_COEF_0"];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn order_and_names() {
        let mut a:HashMap<String,String>=[("position","FLOAT_VECTOR"),("rotation","QUATERNION"),
            ("scale","FLOAT_VECTOR"),("radiance:base","FLOAT4")]
            .iter().map(|(k,v)|(k.to_string(),v.to_string())).collect();
        assert_eq!(detect_sh_order(&a),Some(0));
        for i in 0..3 { a.insert(format!("radiance:sh_{i}"),"FLOAT_VECTOR".into()); }
        assert_eq!(detect_sh_order(&a),Some(1));
        assert_eq!(sh_attribute_name(0),"KHR_gaussian_splatting:SH_DEGREE_1_COEF_0");
        assert_eq!(sh_attribute_name(14),"KHR_gaussian_splatting:SH_DEGREE_3_COEF_6");
    } }

