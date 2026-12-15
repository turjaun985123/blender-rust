//! Per-frame sampling cache for animated properties.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/sampling_cache.py";
pub const ORIGINAL_LINES: u32 = 794;
pub const STATUS: &str = "written-partial: bpy depsgraph/frame evaluation for material, armature, object, light, camera and extras caching omitted; cache keying, ranges and value conversion implemented";

use std::collections::HashMap;
#[derive(Debug, Clone, PartialEq)]
pub enum CachedValue { Float(f64), Int(i64), Bool(bool), Vector(Vec<f64>), Matrix([f64;16]) }
pub type FrameCache = HashMap<String, CachedValue>;
/// Nested cache: action -> slot -> frame -> path -> value.
#[derive(Debug, Default)]
pub struct SamplingCache { pub data: HashMap<String, HashMap<String, HashMap<i64, FrameCache>>> }
pub const POINTER_PATHS: &[&str] = &[
    "/cameras/XXX/orthographic/xmag","/cameras/XXX/orthographic/ymag",
    "/cameras/XXX/perspective/yfov",
    "/extensions/KHR_lights_punctual/lights/XXX/spot.innerConeAngle",
    "/materials/XXX/extensions/KHR_materials_specular/specularColorFactor",
    "/materials/XXX/extensions/KHR_materials_specular/specularFactor",
    "/materials/XXX/pbrMetallicRoughness/baseColorFactor"];
pub fn initialize_data_dict(cache:&mut SamplingCache, action:&str, slot:&str, frame:i64) {
    cache.data.entry(action.into()).or_default()
        .entry(slot.into()).or_default().entry(frame).or_default(); }
impl SamplingCache {
    pub fn store(&mut self, action:&str, slot:&str, frame:i64, path:&str, v:CachedValue) {
        initialize_data_dict(self,action,slot,frame);
        self.data.get_mut(action).unwrap().get_mut(slot).unwrap()
            .get_mut(&frame).unwrap().insert(path.into(),v); }
    pub fn get(&self, action:&str, slot:&str, frame:i64, path:&str) -> Option<&CachedValue> {
        self.data.get(action)?.get(slot)?.get(&frame)?.get(path) }
    pub fn frames(&self, action:&str, slot:&str) -> Vec<i64> {
        let mut f:Vec<i64>=self.data.get(action).and_then(|a| a.get(slot))
            .map(|s| s.keys().copied().collect()).unwrap_or_default();
        f.sort(); f }
}
/// Value at a frame, stepping by `step`: nearest cached frame at or
/// before the request (sampling only stores stepped frames).
pub fn get_cache_data<'a>(cache:&'a SamplingCache, action:&str, slot:&str,
        frame:i64, step:i64, path:&str) -> Option<&'a CachedValue> {
    let step=step.max(1);
    let mut f=frame - frame.rem_euclid(step);
    loop { if let Some(v)=cache.get(action,slot,f,path) { return Some(v); }
        if f<=0 { return cache.get(action,slot,frame,path); } f-=step; } }
pub fn get_range(ranges:&HashMap<String,(f64,f64)>, key:&str) -> Option<(f64,f64)> {
    ranges.get(key).copied() }
pub fn range_frames(start:f64,end:f64,step:f64) -> Vec<f64> {
    if step<=0.0||end<start { return vec![start]; }
    let mut v=Vec::new(); let mut f=start;
    while f<end-1e-9 { v.push(f); f+=step; } v.push(end); v }
/// Texture-transform caching: offset/rotation/scale triples, with the
/// KHR_texture_transform fallback when conversion to TRS fails.
pub fn texture_transform(offset:[f64;2], rotation:f64, scale:[f64;2], convertible:bool)
        -> ([f64;2],f64,[f64;2],Option<&'static str>) {
    if convertible { (offset,rotation,scale,None) }
    else { ([0.0,0.0],0.0,[1.0,1.0],
        Some("Can not convert texture transform to TRS. Keeping default values.")) } }
/// Which cache families run for a frame, from export settings.
#[derive(Debug, Clone, Copy, Default)]
pub struct CachePlan { pub material:bool, pub material_nodetree:bool, pub armature:bool,
    pub object:bool, pub light:bool, pub light_nodetree:bool, pub camera:bool, pub extras:bool }
pub fn cache_plan(export_pointer:bool, morph_anim:bool, extras:bool, has_materials:bool,
        has_armatures:bool, has_lights:bool, has_cameras:bool) -> CachePlan {
    CachePlan{ material:has_materials, material_nodetree:has_materials&&export_pointer,
        armature:has_armatures, object:true,
        light:has_lights, light_nodetree:has_lights&&export_pointer,
        camera:has_cameras, extras:extras||morph_anim } }
pub fn material_caching(cache:&mut SamplingCache,action:&str,slot:&str,frame:i64,
        values:&[(String,CachedValue)]) { for (p,v) in values { cache.store(action,slot,frame,p,v.clone()); } }
pub fn material_nodetree_caching(cache:&mut SamplingCache,action:&str,slot:&str,frame:i64,
        values:&[(String,CachedValue)]) { material_caching(cache,action,slot,frame,values) }
pub fn armature_caching(cache:&mut SamplingCache,action:&str,slot:&str,frame:i64,
        bone:&str, matrix:[f64;16]) {
    cache.store(action,slot,frame,&format!("bones/{bone}/matrix"),CachedValue::Matrix(matrix)); }
pub fn object_caching(cache:&mut SamplingCache,action:&str,slot:&str,frame:i64,
        object:&str, matrix:[f64;16], morph_weights:&[f64]) {
    cache.store(action,slot,frame,&format!("objects/{object}/matrix"),CachedValue::Matrix(matrix));
    if !morph_weights.is_empty() { cache.store(action,slot,frame,
        &format!("objects/{object}/sk"),CachedValue::Vector(morph_weights.to_vec())); } }
pub fn light_caching(cache:&mut SamplingCache,action:&str,slot:&str,frame:i64,
        values:&[(String,CachedValue)]) { material_caching(cache,action,slot,frame,values) }
pub fn light_nodetree_caching(cache:&mut SamplingCache,action:&str,slot:&str,frame:i64,
        values:&[(String,CachedValue)]) { material_caching(cache,action,slot,frame,values) }
pub fn camera_caching(cache:&mut SamplingCache,action:&str,slot:&str,frame:i64,
        values:&[(String,CachedValue)]) { material_caching(cache,action,slot,frame,values) }
pub fn extras_caching(cache:&mut SamplingCache,action:&str,slot:&str,frame:i64,
        values:&[(String,CachedValue)]) { material_caching(cache,action,slot,frame,values) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn stepped_lookup() {
        let mut c=SamplingCache::default();
        c.store("A","s",0,"/x",CachedValue::Float(1.0));
        c.store("A","s",10,"/x",CachedValue::Float(2.0));
        assert_eq!(get_cache_data(&c,"A","s",13,5,"/x"),Some(&CachedValue::Float(2.0)));
        assert_eq!(range_frames(0.0,10.0,5.0),vec![0.0,5.0,10.0]);
    } }

