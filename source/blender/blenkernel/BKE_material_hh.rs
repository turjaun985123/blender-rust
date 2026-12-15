//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_material.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA Material/Object slot storage, node previews and texpaint slots; material slot array logic modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_material.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 281;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)] pub struct MaterialId(pub u64);
/// Material slots of an object or data-block (`Object.mat` / `ID` slots).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MaterialSlots { pub slots:Vec<Option<MaterialId>>, pub active_index:usize }
impl MaterialSlots {
    pub fn len(&self)->usize{ self.slots.len() } pub fn is_empty(&self)->bool{ self.slots.is_empty() }
    /// `BKE_object_material_resize` / `BKE_id_material_resize`.
    pub fn resize(&mut self,new_len:usize){ self.slots.resize(new_len,None);
        self.active_index_sanitize(); }
    pub fn sync_length(&mut self,other_len:usize){ if self.slots.len()<other_len{ self.resize(other_len); } }
    pub fn get(&self,index:usize)->Option<MaterialId>{ self.slots.get(index).copied().flatten() }
    /// `BKE_object_material_assign`: grows the array if needed.
    pub fn assign(&mut self,index:usize,material:Option<MaterialId>){
        if index>=self.slots.len(){ self.resize(index+1); }
        self.slots[index]=material; }
    pub fn append(&mut self,material:Option<MaterialId>)->usize{
        self.slots.push(material); self.slots.len()-1 }
    pub fn clear(&mut self){ self.slots.clear(); self.active_index=0; }
    pub fn slot_find_index(&self,material:MaterialId)->Option<usize>{
        self.slots.iter().position(|s|*s==Some(material)) }
    pub fn slot_add(&mut self)->usize{ self.append(None) }
    pub fn slot_remove(&mut self,index:usize)->bool{
        if index>=self.slots.len(){ return false; }
        self.slots.remove(index); self.active_index_sanitize(); true }
    pub fn slot_used(&self,index:usize)->bool{ self.get(index).is_some() }
    pub fn active_index_sanitize(&mut self){
        self.active_index=if self.slots.is_empty(){0}
            else{self.active_index.min(self.slots.len()-1)}; }
    /// Remove slots not in `used` (`BKE_object_material_remove_unused`).
    pub fn remove_unused(&mut self,used:&std::collections::HashSet<usize>)->usize{
        let before=self.slots.len(); let mut i=0;
        self.slots.retain(|_|{ let keep=used.contains(&i); i+=1; keep });
        self.active_index_sanitize(); before-self.slots.len() }
    pub fn remove_all(&mut self){ self.clear(); }
    /// Remap material indices through `map` (`BKE_object_material_remap_calc` output).
    pub fn remap(&mut self,map:&[Option<MaterialId>]){
        for s in &mut self.slots{ if let Some(m)=*s{
            *s=map.get(m.0 as usize).copied().flatten().or(Some(m)); } } }
    pub fn ensure(&mut self,material:MaterialId)->usize{
        self.slot_find_index(material).unwrap_or_else(||self.append(Some(material))) }
    pub fn index_max(&self)->Option<usize>{ self.slots.iter().rposition(|s|s.is_some()) }
    pub fn used(&self,material:MaterialId)->bool{ self.slot_find_index(material).is_some() }
}
/// Default material kinds (`BKE_material_default_*`).
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum DefaultMaterial { Empty, Holdout, Surface, Volume, Gpencil, Gsplat }
pub fn material_default_name(kind:DefaultMaterial)->&'static str{ match kind{
    DefaultMaterial::Empty=>"Material", DefaultMaterial::Holdout=>"Holdout",
    DefaultMaterial::Surface=>"Surface", DefaultMaterial::Volume=>"Volume",
    DefaultMaterial::Gpencil=>"GPencil", DefaultMaterial::Gsplat=>"GSplat" } }
/// `ramp_blend`: blend two colors by factor.
pub fn ramp_blend(a:[f32;4],b:[f32;4],fac:f32)->[f32;4]{
    let f=fac.clamp(0.0,1.0); std::array::from_fn(|i|a[i]+(b[i]-a[i])*f) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn slots(){ let mut s=MaterialSlots::default();
        s.assign(2,Some(MaterialId(7))); assert_eq!(s.len(),3);
        assert_eq!(s.slot_find_index(MaterialId(7)),Some(2));
        assert_eq!(s.ensure(MaterialId(7)),2); assert_eq!(s.ensure(MaterialId(8)),3);
        s.active_index=99; s.active_index_sanitize(); assert_eq!(s.active_index,3);
        assert_eq!(ramp_blend([0.0;4],[1.0;4],0.5),[0.5;4]); } }
