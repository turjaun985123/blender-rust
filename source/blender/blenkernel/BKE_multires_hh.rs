//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_multires.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: grid displacement storage, subdivision and external files; level/flag logic modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_multires.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 239;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct MultiresModifiedFlags(pub u32);
impl MultiresModifiedFlags { pub const COORDS_MODIFIED:Self=Self(1);
    pub const HIDDEN_MODIFIED:Self=Self(2);
    pub fn contains(self,o:Self)->bool{ self.0&o.0==o.0 } }
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub struct MultiresFlags(pub u32);
impl MultiresFlags { pub const USE_LOCAL_MMD:Self=Self(1<<0);
    pub const USE_RENDER_PARAMS:Self=Self(1<<1); pub const ALLOC_PAINT_MASK:Self=Self(1<<2);
    pub const IGNORE_SIMPLIFY:Self=Self(1<<3);
    pub fn contains(self,o:Self)->bool{ self.0&o.0==o.0 } }
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum ApplyBaseMode { Base, ForSubdivision }
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum MultiresSubdivideModeType { CatmullClark, Simple, Linear }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MultiresUnsubdivideInfo { pub unsupported_grid_count:i32 }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Multires { pub tot_level:i32, pub sculpt_level:i32, pub render_level:i32,
    pub preview_level:i32, pub modified:MultiresModifiedFlags, pub flags:MultiresFlags,
    pub subdivide_mode:Option<MultiresSubdivideModeType>, pub has_mdisps:bool }
impl Multires {
    /// `multires_set_tot_level`: clamp dependent levels.
    pub fn set_tot_level(&mut self,level:i32){ self.tot_level=level.max(0);
        self.sculpt_level=self.sculpt_level.min(self.tot_level);
        self.render_level=self.render_level.min(self.tot_level);
        self.preview_level=self.preview_level.min(self.tot_level); }
    pub fn mark_as_modified(&mut self,flags:MultiresModifiedFlags){
        self.modified.0|=flags.0; }
    pub fn customdata_delete(&mut self){ self.has_mdisps=false; self.modified.0=0; }
    /// Grid resolution multiplier at a level: each level doubles.
    pub fn grid_size(level:i32)->i32{ 1<<(level.max(0)+1) }
    /// Total grid points for `faces` base faces at `level`.
    pub fn total_grid_points(&self,faces:usize,level:i32)->usize{
        let g=Self::grid_size(level) as usize; faces*g*g }
    pub fn topology_changed(&mut self){ self.customdata_delete(); }
}
/// Bilinear sample of a displacement grid (`old_mdisps_bilinear` model).
pub fn mdisps_bilinear(grid:&[[f32;3]],grid_size:usize,u:f32,v:f32)->[f32;3]{
    if grid.is_empty()||grid_size==0{ return [0.0;3]; }
    let x=(u.clamp(0.0,1.0)*(grid_size-1) as f32); let y=(v.clamp(0.0,1.0)*(grid_size-1) as f32);
    let (x0,y0)=(x.floor() as usize,y.floor() as usize);
    let (x1,y1)=((x0+1).min(grid_size-1),(y0+1).min(grid_size-1));
    let (fx,fy)=(x-x0 as f32,y-y0 as f32);
    let at=|xx:usize,yy:usize|grid.get(yy*grid_size+xx).copied().unwrap_or([0.0;3]);
    std::array::from_fn(|k|{ let top=at(x0,y0)[k]*(1.0-fx)+at(x1,y0)[k]*fx;
        let bottom=at(x0,y1)[k]*(1.0-fx)+at(x1,y1)[k]*fx;
        top*(1.0-fy)+bottom*fy }) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn levels(){ let mut m=Multires{ sculpt_level:5, render_level:5,
        preview_level:5, ..Default::default() };
        m.set_tot_level(2); assert_eq!(m.sculpt_level,2);
        assert_eq!(Multires::grid_size(0),2); assert_eq!(m.total_grid_points(6,1),96);
        m.mark_as_modified(MultiresModifiedFlags::COORDS_MODIFIED);
        assert!(m.modified.contains(MultiresModifiedFlags::COORDS_MODIFIED)); } }
