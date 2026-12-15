//! Combine Bundle node execution.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_combine_bundle.cc";
pub const ORIGINAL_LINES: u32 = 341;
pub const STATUS: &str = "written-partial: compositor operation, blend IO and UI omitted; bundle assembly modeled";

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
    SocketDef { direction: Direction::Output, socket_type: SocketType::Bundle, name: "Bundle" },
];


pub const NODE_IDNAME:&str="NodeCombineBundle";
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct BundleItem{ pub name:String, pub socket_type:SocketType }
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Bundle{ pub slots:Vec<(String,SocketType,f64)> }
pub fn validate_name(name:&str, existing:&[BundleItem])->Result<(),String>{
    if name.trim().is_empty(){return Err("Bundle item name must not be empty".into());}
    if existing.iter().any(|i|i.name==name){
        return Err(format!("Duplicate bundle item: {name}"));}
    Ok(()) }
/// Assemble a bundle from item definitions and input values (by item order);
/// missing inputs default to zero.
pub fn node_geo_exec(items:&[BundleItem], values:&[f64])->Result<Bundle,String>{
    let mut seen:Vec<BundleItem>=Vec::new();
    for item in items{ validate_name(&item.name,&seen)?; seen.push(item.clone()); }
    Ok(Bundle{slots:items.iter().enumerate()
        .map(|(i,it)|(it.name.clone(),it.socket_type,values.get(i).copied().unwrap_or(0.0)))
        .collect()}) }
impl Bundle{
    pub fn get(&self,name:&str)->Option<(SocketType,f64)>{
        self.slots.iter().find(|s|s.0==name).map(|s|(s.1,s.2)) }
    /// Sync: item definitions derived from an existing bundle.
    pub fn items(&self)->Vec<BundleItem>{
        self.slots.iter().map(|s|BundleItem{name:s.0.clone(),socket_type:s.1}).collect() }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn bundle(){ let items=vec![
            BundleItem{name:"x".into(),socket_type:SocketType::Float},
            BundleItem{name:"y".into(),socket_type:SocketType::Int}];
        let b=node_geo_exec(&items,&[1.5]).unwrap();
        assert_eq!(b.get("x").unwrap().1,1.5); assert_eq!(b.get("y").unwrap().1,0.0);
        let dup=vec![items[0].clone(),items[0].clone()];
        assert!(node_geo_exec(&dup,&[]).is_err()); }
}
