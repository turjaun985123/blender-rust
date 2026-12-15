//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mball.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA MetaBall/MetaElem storage and depsgraph update; selection, bounds and transform logic modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mball.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 112;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MetaElem { pub co:[f32;3], pub radius:f32, pub stiffness:f32,
    pub selected:bool, pub elem_type:i32 }
impl Default for MetaElem { fn default()->Self{ Self{ co:[0.0;3], radius:1.0,
    stiffness:2.0, selected:false, elem_type:0 } } }
impl MetaElem {
    /// `BKE_mball_element_display_radius_calc_with_stiffness`:
    /// display radius shrinks as stiffness grows.
    pub fn display_radius(&self)->f32{
        if self.stiffness<=0.0{ self.radius } else { self.radius/(1.0+self.stiffness*0.5).sqrt() } }
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MetaBall { pub name:String, pub elems:Vec<MetaElem>, pub basis:Option<usize> }
impl MetaBall {
    pub fn add(name:&str)->Self{ Self{ name:name.to_string(), ..Default::default() } }
    pub fn element_add(&mut self,co:[f32;3])->&mut MetaElem{
        self.elems.push(MetaElem{ co, ..Default::default() }); self.elems.last_mut().unwrap() }
    pub fn is_any_selected(&self)->bool{ self.elems.iter().any(|e|e.selected) }
    pub fn is_any_unselected(&self)->bool{ self.elems.iter().any(|e|!e.selected) }
    pub fn select_count(&self)->usize{ self.elems.iter().filter(|e|e.selected).count() }
    pub fn select_all(&mut self){ for e in &mut self.elems{ e.selected=true; } }
    pub fn deselect_all(&mut self){ for e in &mut self.elems{ e.selected=false; } }
    pub fn select_swap(&mut self){ for e in &mut self.elems{ e.selected=!e.selected; } }
    pub fn is_basis(&self,index:usize)->bool{ self.basis==Some(index) }
    pub fn basis_find(&self)->Option<usize>{ self.basis.or(if self.elems.is_empty(){None}else{Some(0)}) }
    pub fn minmax(&self)->Option<([f32;3],[f32;3])>{ if self.elems.is_empty(){ return None; }
        let mut mn=[f32::INFINITY;3]; let mut mx=[f32::NEG_INFINITY;3];
        for e in &self.elems{ for i in 0..3{ mn[i]=mn[i].min(e.co[i]-e.radius);
            mx[i]=mx[i].max(e.co[i]+e.radius); } }
        Some((mn,mx)) }
    pub fn center_median(&self)->Option<[f32;3]>{ if self.elems.is_empty(){ return None; }
        let mut c=[0.0;3]; for e in &self.elems{ for i in 0..3{ c[i]+=e.co[i]; } }
        Some(std::array::from_fn(|i|c[i]/self.elems.len() as f32)) }
    pub fn center_bounds(&self)->Option<[f32;3]>{ self.minmax().map(|(mn,mx)|
        std::array::from_fn(|i|(mn[i]+mx[i])*0.5)) }
    pub fn translate(&mut self,delta:[f32;3]){ for e in &mut self.elems{
        for i in 0..3{ e.co[i]+=delta[i]; } } }
    pub fn transform(&mut self,matrix:&[[f32;4];4]){ for e in &mut self.elems{
        let co=e.co; for i in 0..3{ e.co[i]=matrix[i][0]*co[0]+matrix[i][1]*co[1]
            +matrix[i][2]*co[2]+matrix[i][3]; } } }
    pub fn properties_copy(&mut self,src:&MetaBall){ self.basis=src.basis; }
}
pub fn is_any_selected_multi(balls:&[MetaBall])->bool{ balls.iter().any(|b|b.is_any_selected()) }
pub fn select_count_multi(balls:&[MetaBall])->usize{ balls.iter().map(|b|b.select_count()).sum() }
#[cfg(test)] mod tests { use super::*;
    #[test] fn mball(){ let mut m=MetaBall::add("Meta"); m.element_add([0.0;3]);
        m.element_add([2.0,0.0,0.0]); m.select_all();
        assert_eq!(m.select_count(),2); assert_eq!(m.center_median(),Some([1.0,0.0,0.0]));
        assert_eq!(m.minmax(),Some(([-1.0,-1.0,-1.0],[3.0,1.0,1.0])));
        m.select_swap(); assert!(!m.is_any_selected()); } }
