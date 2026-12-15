//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh_remap.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: nearest-surface remap computation (BVH); weighted source-item storage and interpolation modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh_remap.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 111;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
/// One destination element's weighted sources (`MeshPairRemapItem`).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshPairRemapItem { pub indices_src:Vec<i32>, pub weights_src:Vec<f32>,
    pub island:i32 }
impl MeshPairRemapItem {
    pub fn sources_num(&self)->usize{ self.indices_src.len() }
    pub fn is_valid(&self)->bool{ !self.indices_src.is_empty()
        && self.indices_src.len()==self.weights_src.len() }
    /// `BKE_mesh_remap_item_define_invalid`
    pub fn define_invalid(&mut self){ self.indices_src.clear(); self.weights_src.clear(); }
    pub fn normalize_weights(&mut self){ let sum:f32=self.weights_src.iter().sum();
        if sum>0.0{ for w in &mut self.weights_src{ *w/=sum; } } }
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MeshPairRemap { pub items:Vec<MeshPairRemapItem> }
impl MeshPairRemap {
    pub fn init(items_num:usize)->Self{ Self{ items:vec![MeshPairRemapItem::default();items_num] } }
    pub fn items_num(&self)->usize{ self.items.len() }
    pub fn free(&mut self){ self.items.clear(); }
    /// Interpolate a scalar attribute from source to destination.
    pub fn interp_scalar(&self,src:&[f32])->Vec<f32>{ self.items.iter().map(|item|{
        item.indices_src.iter().zip(&item.weights_src)
            .map(|(i,w)|src.get(*i as usize).copied().unwrap_or(0.0)*w).sum() }).collect() }
    pub fn interp_vec3(&self,src:&[[f32;3]])->Vec<[f32;3]>{ self.items.iter().map(|item|{
        let mut out=[0.0;3];
        for (i,w) in item.indices_src.iter().zip(&item.weights_src){
            if let Some(v)=src.get(*i as usize){ for k in 0..3{ out[k]+=v[k]*w; } } }
        out }).collect() }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn interp(){ let mut r=MeshPairRemap::init(1);
        r.items[0].indices_src=vec![0,1]; r.items[0].weights_src=vec![1.0,3.0];
        r.items[0].normalize_weights();
        assert_eq!(r.interp_scalar(&[0.0,4.0]),vec![3.0]);
        r.items[0].define_invalid(); assert!(!r.items[0].is_valid()); } }
