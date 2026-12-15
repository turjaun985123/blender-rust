//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mesh.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA Mesh/CustomData, BMesh conversion, orco and batch cache; geometry queries and dirty-mode logic modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mesh.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 461;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
/// Minimal mesh topology model shared by this header's operations.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh { pub positions:Vec<[f32;3]>, pub edges:Vec<[u32;2]>,
    pub corner_verts:Vec<u32>, pub face_offsets:Vec<u32> }
impl Mesh {
    pub fn verts_num(&self)->usize{ self.positions.len() }
    pub fn edges_num(&self)->usize{ self.edges.len() }
    pub fn corners_num(&self)->usize{ self.corner_verts.len() }
    pub fn faces_num(&self)->usize{ self.face_offsets.len().saturating_sub(1) }
    pub fn face_corners(&self,face:usize)->std::ops::Range<usize>{
        self.face_offsets[face] as usize..self.face_offsets[face+1] as usize }
    pub fn face_verts(&self,face:usize)->Vec<u32>{
        self.face_corners(face).map(|c|self.corner_verts[c]).collect() }
    pub fn clear_geometry(&mut self){ *self=Self::default(); }
}

#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(i8)]
pub enum MeshBatchDirtyMode { All=0, Select, SelectPaint, Shading, UvEditAll, UvEditSelect }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct LoopNormalSpace { pub vec_lnor:[f32;3], pub vec_ref:[f32;3],
    pub vec_ortho:[f32;3], pub ref_alpha:f32, pub ref_beta:f32, pub loops:Vec<u32>, pub flags:i8 }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct LoopNormalSpaceArray { pub spaces:Vec<LoopNormalSpace>, pub data_type:i8 }
impl LoopNormalSpaceArray {
    pub fn init()->Self{ Self::default() }
    pub fn clear(&mut self){ self.spaces.clear(); }
    pub fn spaces_num(&self)->usize{ self.spaces.len() }
    pub fn create(&mut self,space:LoopNormalSpace)->usize{ self.spaces.push(space); self.spaces.len()-1 }
}
impl Mesh {
    pub fn add(name:&str)->(String,Mesh){ (name.to_string(),Mesh::default()) }
    pub fn calc_area(&self)->f32{ let mut area=0.0;
        for f in 0..self.faces_num(){ let v=self.face_verts(f);
            for i in 1..v.len().saturating_sub(1){
                area+=tri_area(self.positions[v[0] as usize],
                    self.positions[v[i] as usize],self.positions[v[i+1] as usize]); } }
        area }
    pub fn center_median(&self)->Option<[f32;3]>{ if self.positions.is_empty(){ return None; }
        let mut c=[0.0;3]; for p in &self.positions{ for i in 0..3{ c[i]+=p[i]; } }
        Some(std::array::from_fn(|i|c[i]/self.positions.len() as f32)) }
    pub fn center_of_surface(&self)->Option<[f32;3]>{
        let mut c=[0.0;3]; let mut total=0.0;
        for f in 0..self.faces_num(){ let v=self.face_verts(f);
            for i in 1..v.len().saturating_sub(1){
                let (a,b,d)=(self.positions[v[0] as usize],self.positions[v[i] as usize],
                    self.positions[v[i+1] as usize]);
                let area=tri_area(a,b,d); total+=area;
                for k in 0..3{ c[k]+=(a[k]+b[k]+d[k])/3.0*area; } } }
        if total<=0.0{ None } else { Some(std::array::from_fn(|i|c[i]/total)) } }
    /// Signed volume / centre of volume via divergence theorem.
    pub fn volume_and_center(&self)->(f32,Option<[f32;3]>){
        let mut vol=0.0; let mut c=[0.0;3];
        for f in 0..self.faces_num(){ let v=self.face_verts(f);
            for i in 1..v.len().saturating_sub(1){
                let (a,b,d)=(self.positions[v[0] as usize],self.positions[v[i] as usize],
                    self.positions[v[i+1] as usize]);
                let tet=dot(a,cross(b,d))/6.0; vol+=tet;
                for k in 0..3{ c[k]+=(a[k]+b[k]+d[k])*0.25*tet; } } }
        if vol.abs()<f32::EPSILON{ (vol,None) }
        else { (vol,Some(std::array::from_fn(|i|c[i]/vol))) } }
    pub fn material_index_used(&self,indices:&[i32],index:i32)->bool{ indices.contains(&index) }
    pub fn material_index_clear(indices:&mut [i32]){ indices.fill(0); }
    pub fn material_remap(indices:&mut [i32],map:&[i32]){
        for i in indices{ if let Some(&m)=map.get(*i as usize){ *i=m; } } }
    pub fn texspace_calc(&self)->([f32;3],[f32;3]){
        let mut mn=[f32::INFINITY;3]; let mut mx=[f32::NEG_INFINITY;3];
        for p in &self.positions{ for i in 0..3{ mn[i]=mn[i].min(p[i]); mx[i]=mx[i].max(p[i]); } }
        if self.positions.is_empty(){ return ([0.0;3],[1.0;3]); }
        (std::array::from_fn(|i|(mn[i]+mx[i])*0.5),
         std::array::from_fn(|i|((mx[i]-mn[i])*0.5).max(f32::EPSILON))) }
    pub fn count_selected(&self,selected:&[bool])->usize{
        selected.iter().filter(|s|**s).count() }
}
pub fn tri_area(a:[f32;3],b:[f32;3],c:[f32;3])->f32{
    let u=sub(b,a); let v=sub(c,a); let cr=cross(u,v); 0.5*dot(cr,cr).sqrt() }
pub fn sub(a:[f32;3],b:[f32;3])->[f32;3]{ std::array::from_fn(|i|a[i]-b[i]) }
pub fn cross(a:[f32;3],b:[f32;3])->[f32;3]{
    [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]] }
pub fn dot(a:[f32;3],b:[f32;3])->f32{ a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
#[cfg(test)] mod tests { use super::*;
    #[test] fn area_volume(){ let m=Mesh{ positions:vec![[0.0;3],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
        corner_verts:vec![0,1,2,3], face_offsets:vec![0,4], ..Default::default() };
        assert!((m.calc_area()-1.0).abs()<1e-6);
        assert_eq!(m.center_median(),Some([0.5,0.5,0.0])); } }
