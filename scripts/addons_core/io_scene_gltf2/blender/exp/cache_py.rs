//! Memoization caches for gather functions.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/cache.py";
pub const ORIGINAL_LINES: u32 = 204;
pub const STATUS: &str = "written-partial: bpy-object identity keys omitted; memoization caches implemented over string keys";

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;
/// Generic memo cache with explicit reset (upstream: cached/cached_by_key).
#[derive(Debug, Default)]
pub struct MemoCache<V> { map: HashMap<u64, V> }
impl<V: Clone> MemoCache<V> {
    pub fn new() -> Self { Self{map:HashMap::new()} }
    pub fn reset_cache(&mut self) { self.map.clear(); }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn get_or_insert_with(&mut self, key:u64, f:impl FnOnce()->V) -> V {
        self.map.entry(key).or_insert_with(f).clone() }
}
pub fn hash_key(parts:&[&str]) -> u64 {
    let mut h=DefaultHasher::new();
    for p in parts { p.hash(&mut h); "_".hash(&mut h); }
    h.finish() }
/// Default key: argument identities joined, excluding export_settings
/// (which changes identity per call upstream and is keyed separately).
pub fn default_key(args:&[&str]) -> u64 {
    let kept:Vec<&str>=args.iter().copied()
        .filter(|a| *a!="export_settings" && *a!="__export_settings").collect();
    hash_key(&kept) }
pub fn cached_by_key<V:Clone>(cache:&mut MemoCache<V>, key_parts:&[&str],
        f:impl FnOnce()->V) -> V { cache.get_or_insert_with(hash_key(key_parts),f) }
pub fn cached<V:Clone>(cache:&mut MemoCache<V>, args:&[&str], f:impl FnOnce()->V) -> V {
    cache.get_or_insert_with(default_key(args),f) }
/// Driver-baking detection: a value tuple flagged as baked drivers.
pub fn is_driver_baking(val:&[&str]) -> bool {
    val.len()>=2 && val[0]=="__driver_baking" }
/// Object cache keyed by (object, armature) pair; reset clears all.
#[derive(Debug, Default)]
pub struct ObjectCache<V> { map: HashMap<(String,String), V> }
impl<V: Clone> ObjectCache<V> {
    pub fn reset_all_cache(&mut self) { self.map.clear(); }
    pub fn datacache(&mut self, object:&str, armature:&str, f:impl FnOnce()->V) -> V {
        self.map.entry((object.into(),armature.into())).or_insert_with(f).clone() }
}
/// Shape-key driver discovery cache, keyed by object name.
#[derive(Debug, Default)]
pub struct SkDriverDiscoverCache { map: HashMap<String, Vec<String>> }
impl SkDriverDiscoverCache {
    pub fn reset_cache(&mut self) { self.map.clear(); }
    pub fn discover(&mut self, object:&str, f:impl FnOnce()->Vec<String>) -> Vec<String> {
        self.map.entry(object.into()).or_insert_with(f).clone() }
}
pub fn clear_all_caches<V>(a:&mut MemoCache<V>, b:&mut ObjectCache<V>,
        c:&mut SkDriverDiscoverCache) {
    a.reset_cache(); b.reset_all_cache(); c.reset_cache(); }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn memoizes() {
        let mut c=MemoCache::new(); let mut calls=0;
        for _ in 0..3 { cached(&mut c,&["obj","export_settings"],|| {calls+=1; 7}); }
        assert_eq!(calls,1); c.reset_cache(); assert!(c.is_empty());
    } }

