//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_lightprobe.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA LightProbe fields, blend read/write and cache storage; type/cache-frame logic modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_lightprobe.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 74;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
/// `eLightProbeType` values as stored in DNA (sphere/plane/grid family).
#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(i8)]
pub enum LightProbeType { Sphere=0, Plane=1, Grid=2 }
#[derive(Clone,Debug)]
pub struct LightProbe { pub name:String, pub probe_type:LightProbeType,
    pub grid_resolution:[i32;3], pub clip_start:f32, pub clip_end:f32 }
impl Default for LightProbe { fn default()->Self{ Self{ name:String::new(),
    probe_type:LightProbeType::Sphere, grid_resolution:[4,4,4], clip_start:0.1, clip_end:1000.0 } } }
pub fn bke_lightprobe_add(name:&str)->LightProbe{ LightProbe{ name:name.to_string(), ..Default::default() } }
pub fn bke_lightprobe_type_set(probe:&mut LightProbe,t:LightProbeType){ probe.probe_type=t; }
/// One irradiance grid cache frame: baked sample data per grid point.
#[derive(Clone,Debug,Default)]
pub struct LightProbeGridCacheFrame { pub resolution:[i32;3], pub samples:Vec<[f32;4]> }
impl LightProbeGridCacheFrame {
    pub fn create(resolution:[i32;3])->Self{ let n=resolution.iter().product::<i32>().max(0) as usize;
        Self{ resolution, samples:vec![[0.0;4];n] } }
    pub fn copy(&self)->Self{ self.clone() }
    /// `BKE_lightprobe_grid_cache_frame_sample_count`
    pub fn sample_count(&self)->i64{ self.samples.len() as i64 }
}
#[derive(Clone,Debug,Default)]
pub struct LightProbeObjectCache { pub frames:Vec<LightProbeGridCacheFrame>, pub is_baked:bool }
impl LightProbeObjectCache {
    pub fn create()->Self{ Self::default() }
    pub fn copy(&self)->Self{ self.clone() }
    pub fn free(&mut self){ self.frames.clear(); self.is_baked=false; }
    pub fn total_samples(&self)->i64{ self.frames.iter().map(|f|f.sample_count()).sum() }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn cache(){ let mut p=bke_lightprobe_add("Probe");
        bke_lightprobe_type_set(&mut p,LightProbeType::Grid);
        let f=LightProbeGridCacheFrame::create([2,3,4]); assert_eq!(f.sample_count(),24);
        let mut c=LightProbeObjectCache::create(); c.frames.push(f.copy());
        assert_eq!(c.total_samples(),24); c.free(); assert_eq!(c.total_samples(),0); } }
