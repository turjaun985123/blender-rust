//! Bake node: cached/passthrough state, bake items, frame range.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_bake.cc";
pub const ORIGINAL_LINES: u32 = 824;
pub const STATUS: &str = "written-partial: disk/packed bake IO, lazy-function graph, data-block mapping and UI omitted; cache state machine modeled";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketType { Float, Int, Bool, Vector, Color, Geometry, String, Object,
    Collection, Material, Image, Rotation, Matrix, Bundle, Closure, List, Grid, Menu, Dynamic }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction { Input, Output }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef { pub direction: Direction, pub socket_type: SocketType, pub name: &'static str }
pub type Vec3 = [f32; 3];
pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn v_scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn v_len(a: Vec3) -> f32 { v_dot(a, a).sqrt() }
pub fn v_norm(a: Vec3) -> Vec3 { let l=v_len(a); if l>1e-8 { v_scale(a,1.0/l) } else { [0.0;3] } }
pub fn socket_named(name: &str, direction: Direction) -> Option<&'static SocketDef> {
    SOCKETS.iter().find(|s| s.name==name && s.direction==direction) }

pub const SOCKETS: &[SocketDef] = &[
    SocketDef { direction: Direction::Input, socket_type: SocketType::Dynamic, name: "Item" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Item" },
];


pub const NODE_IDNAME:&str="GeometryNodeBake";
pub const OPERATORS:&[&str]=&["OBJECT_OT_geometry_node_bake_single",
    "OBJECT_OT_geometry_node_bake_pack_single"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BakeMode{ Still, Animation }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BakeTarget{ Packed, Disk }
#[derive(Clone,Debug,PartialEq)]
pub struct BakeItem{ pub name:String, pub socket_type:SocketType }
#[derive(Clone,Debug,PartialEq)]
pub struct Properties{ pub mode:BakeMode, pub target:BakeTarget, pub custom_path:String,
    pub custom_range:bool, pub start_frame:i32, pub end_frame:i32, pub items:Vec<BakeItem> }
impl Default for Properties{fn default()->Self{Self{mode:BakeMode::Still,
    target:BakeTarget::Packed,custom_path:String::new(),custom_range:false,
    start_frame:1,end_frame:250,items:Vec::new()}}}
#[derive(Clone,Debug,PartialEq)]
pub enum BakeState{ NotBaked, Baked{ frame:i32 }, BakedAnimation{ start:i32, end:i32 } }
impl BakeState{
    pub fn get_baked_string(&self)->&'static str{
        match self{BakeState::NotBaked=>"Not Baked",_=>"Baked"} }
    pub fn get_bake_state_string(&self)->String{
        match self{BakeState::NotBaked=>"Not baked".into(),
            BakeState::Baked{frame}=>format!("Baked frame {frame}"),
            BakeState::BakedAnimation{start,end}=>format!("Baked frames {start}-{end}")} }
}
/// Effective frame range: custom range wins, otherwise scene range; an
/// inverted range is normalized, still mode collapses to one frame.
pub fn effective_range(p:&Properties, scene:(i32,i32), frame:i32)->(i32,i32){
    if p.mode==BakeMode::Still{ return (frame,frame); }
    let (a,b)=if p.custom_range{(p.start_frame,p.end_frame)}else{scene};
    if a<=b{(a,b)}else{(b,a)} }
/// Lazy-function decision: baked values are served from cache, everything
/// else passes through from the inputs. Baking inside a zone is rejected.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BakeDecision{ PassThrough, OutputCached, OutputMixed, ErrorInZone }
pub fn decide(state:&BakeState, in_zone:bool, frame:i32)->BakeDecision{
    if in_zone{ return BakeDecision::ErrorInZone; }
    match state{
        BakeState::NotBaked=>BakeDecision::PassThrough,
        BakeState::Baked{frame:f} if *f==frame=>BakeDecision::OutputCached,
        BakeState::Baked{..}=>BakeDecision::OutputMixed,
        BakeState::BakedAnimation{start,end} if frame>=*start&&frame<=*end=>
            BakeDecision::OutputCached,
        BakeState::BakedAnimation{..}=>BakeDecision::OutputMixed,
    } }
pub const ERROR_CANNOT_BAKE_IN_ZONE:&str="Cannot bake in zone";
/// Cache store keyed by item name for one frame.
#[derive(Clone,Debug,Default)]
pub struct BakeCache{ pub frame:i32, pub values:Vec<(String,f64)> }
impl BakeCache{
    pub fn store(&mut self,frame:i32,values:Vec<(String,f64)>){
        self.frame=frame; self.values=values; }
    pub fn output_cached_state(&self,frame:i32)->Option<&Vec<(String,f64)>>{
        if self.frame==frame{Some(&self.values)}else{None} }
    pub fn set_default_outputs(items:&[BakeItem])->Vec<(String,f64)>{
        items.iter().map(|i|(i.name.clone(),0.0)).collect() }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn bake(){ let p=Properties{mode:BakeMode::Animation,custom_range:true,
            start_frame:10,end_frame:5,..Default::default()};
        assert_eq!(effective_range(&p,(1,250),3),(5,10));
        assert_eq!(decide(&BakeState::NotBaked,false,1),BakeDecision::PassThrough);
        assert_eq!(decide(&BakeState::Baked{frame:2},true,2),BakeDecision::ErrorInZone);
        assert_eq!(decide(&BakeState::Baked{frame:2},false,3),BakeDecision::OutputMixed); }
}
