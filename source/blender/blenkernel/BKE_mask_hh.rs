//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_mask.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Omission: DNA Mask/MaskLayer/MaskSpline storage, rasterizer and feather evaluation; layer/spline/point geometry and shape-key logic modelled.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_mask.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 417;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";
#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(i32)]
pub enum MaskWhichHandle { None=0, Stick=1, Left=2, Right=3, Both=4 }
#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(i32)]
pub enum MaskHandleMode { Stick=1, IndividualHandles=2 }
#[derive(Clone,Copy,PartialEq,Eq,Debug)] #[repr(i32)]
pub enum MaskSign { Neg=-1, Any=0, Pos=1 }
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MaskSplinePoint { pub bezt_co:[f32;2], pub handle_left:[f32;2],
    pub handle_right:[f32;2], pub weight:f32, pub radius:f32,
    pub handle_mode:MaskHandleMode, pub selected:bool }
impl Default for MaskSplinePoint { fn default()->Self{ Self{ bezt_co:[0.0;2],
    handle_left:[0.0;2], handle_right:[0.0;2], weight:1.0, radius:0.0,
    handle_mode:MaskHandleMode::Stick, selected:false } } }
impl MaskSplinePoint {
    pub fn handles_mode_get(&self)->MaskHandleMode{ self.handle_mode }
    /// Swap left/right handles (`BKE_mask_point_direction_switch`).
    pub fn direction_switch(&mut self){ std::mem::swap(&mut self.handle_left,&mut self.handle_right); }
    pub fn select_set(&mut self,selected:bool){ self.selected=selected; }
    /// Point on the cubic segment to `next` at `u` (`BKE_mask_point_segment_co`).
    pub fn segment_co(&self,next:&MaskSplinePoint,u:f32)->[f32;2]{
        let (p0,p1,p2,p3)=(self.bezt_co,self.handle_right,next.handle_left,next.bezt_co);
        let v=1.0-u; let w=[v*v*v,3.0*v*v*u,3.0*v*u*u,u*u*u];
        [w[0]*p0[0]+w[1]*p1[0]+w[2]*p2[0]+w[3]*p3[0],
         w[0]*p0[1]+w[1]*p1[1]+w[2]*p2[1]+w[3]*p3[1]] }
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MaskSpline { pub points:Vec<MaskSplinePoint>, pub cyclic:bool, pub weight:f32 }
impl MaskSpline {
    pub fn direction_switch(&mut self){ self.points.reverse();
        for p in &mut self.points{ p.direction_switch(); } }
    /// Resolution: segments sampled per point pair.
    pub fn resolution(&self)->usize{ if self.points.len()<2{0}
        else if self.cyclic{self.points.len()}else{self.points.len()-1} }
    pub fn evaluate(&self,samples_per_segment:usize)->Vec<[f32;2]>{
        let mut out=Vec::new(); let n=self.resolution();
        for i in 0..n{ let a=&self.points[i]; let b=&self.points[(i+1)%self.points.len()];
            for s in 0..samples_per_segment.max(1){
                out.push(a.segment_co(b,s as f32/samples_per_segment.max(1) as f32)); } }
        if !self.cyclic{ if let Some(p)=self.points.last(){ out.push(p.bezt_co); } }
        out }
}
#[derive(Clone,Debug,PartialEq)]
pub struct MaskLayerShapeElem { pub point:[[f32;2];3], pub weight:f32, pub radius:f32 }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MaskLayerShape { pub frame:i32, pub elems:Vec<MaskLayerShapeElem> }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MaskLayer { pub name:String, pub splines:Vec<MaskSpline>,
    pub shapes:Vec<MaskLayerShape>, pub hide:bool }
impl MaskLayer {
    pub fn shape_totvert(&self)->usize{ self.splines.iter().map(|s|s.points.len()).sum() }
    pub fn is_animated(&self)->bool{ self.shapes.len()>1 }
    pub fn shape_find_frame(&self,frame:i32)->Option<&MaskLayerShape>{
        self.shapes.iter().find(|s|s.frame==frame) }
    pub fn shape_verify_frame(&mut self,frame:i32)->&mut MaskLayerShape{
        if let Some(i)=self.shapes.iter().position(|s|s.frame==frame){ return &mut self.shapes[i]; }
        self.shapes.push(MaskLayerShape{ frame, elems:Vec::new() });
        self.shapes.sort_by_key(|s|s.frame);
        let i=self.shapes.iter().position(|s|s.frame==frame).unwrap(); &mut self.shapes[i] }
    pub fn shape_sort(&mut self){ self.shapes.sort_by_key(|s|s.frame); }
    /// Capture current points as a shape (`BKE_mask_layer_shape_from_mask`).
    pub fn shape_from_mask(&mut self,frame:i32){
        let elems=self.splines.iter().flat_map(|s|s.points.iter()).map(|p|MaskLayerShapeElem{
            point:[p.handle_left,p.bezt_co,p.handle_right],weight:p.weight,radius:p.radius }).collect();
        self.shape_verify_frame(frame).elems=elems; }
}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mask { pub name:String, pub layers:Vec<MaskLayer>, pub active_layer:usize }
impl Mask {
    pub fn new(name:&str)->Self{ Self{ name:name.to_string(), ..Default::default() } }
    pub fn layer_new(&mut self,name:&str)->&mut MaskLayer{
        let unique=self.layer_unique_name(name);
        self.layers.push(MaskLayer{ name:unique, ..Default::default() });
        self.active_layer=self.layers.len()-1; self.layers.last_mut().unwrap() }
    pub fn layer_unique_name(&self,name:&str)->String{
        if !self.layers.iter().any(|l|l.name==name){ return name.to_string(); }
        for n in 1..1000{ let c=format!("{name}.{n:03}");
            if !self.layers.iter().any(|l|l.name==c){ return c; } }
        name.to_string() }
    pub fn layer_active(&self)->Option<&MaskLayer>{ self.layers.get(self.active_layer) }
    pub fn layer_by_name(&self,name:&str)->Option<&MaskLayer>{
        self.layers.iter().find(|l|l.name==name) }
    pub fn layer_active_set(&mut self,index:usize)->bool{
        if index<self.layers.len(){ self.active_layer=index; true } else { false } }
    pub fn layer_remove(&mut self,index:usize)->bool{
        if index>=self.layers.len(){ return false; }
        self.layers.remove(index);
        self.active_layer=self.active_layer.min(self.layers.len().saturating_sub(1)); true }
    pub fn is_animated(&self)->bool{ self.layers.iter().any(|l|l.is_animated()) }
    pub fn get_duration(&self)->(i32,i32){ let mut frames:Vec<i32>=self.layers.iter()
        .flat_map(|l|l.shapes.iter().map(|s|s.frame)).collect();
        frames.sort_unstable();
        (frames.first().copied().unwrap_or(0),frames.last().copied().unwrap_or(0)) }
}
/// Frame <-> mask coordinate conversion (aspect-corrected).
pub fn mask_coord_from_frame(co:[f32;2],frame_size:[f32;2])->[f32;2]{
    [co[0]/frame_size[0].max(1.0),co[1]/frame_size[1].max(1.0)] }
pub fn mask_coord_to_frame(co:[f32;2],frame_size:[f32;2])->[f32;2]{
    [co[0]*frame_size[0],co[1]*frame_size[1]] }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MaskClipboard { pub layer:Option<MaskLayer> }
impl MaskClipboard {
    pub fn copy_from_layer(&mut self,layer:&MaskLayer){ self.layer=Some(layer.clone()); }
    pub fn is_empty(&self)->bool{ self.layer.is_none() }
    pub fn paste_to_layer(&self)->Option<MaskLayer>{ self.layer.clone() }
    pub fn free(&mut self){ self.layer=None; }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn mask_layers(){ let mut m=Mask::new("M"); m.layer_new("Layer"); m.layer_new("Layer");
        assert_eq!(m.layers[1].name,"Layer.001");
        let l=&mut m.layers[0]; l.splines.push(MaskSpline{ cyclic:false,weight:1.0,points:vec![
            MaskSplinePoint{ bezt_co:[0.0,0.0],handle_right:[0.5,0.0],..Default::default() },
            MaskSplinePoint{ bezt_co:[1.0,0.0],handle_left:[0.5,0.0],..Default::default() }] });
        assert_eq!(l.splines[0].evaluate(2).len(),3);
        l.shape_from_mask(1); l.shape_from_mask(10); assert!(m.is_animated());
        assert_eq!(m.get_duration(),(1,10)); } }
