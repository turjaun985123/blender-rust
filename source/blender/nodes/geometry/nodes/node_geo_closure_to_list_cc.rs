//! Closure to List: evaluate closure per index into lists.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_closure_to_list.cc";
pub const ORIGINAL_LINES: u32 = 309;
pub const STATUS: &str = "written-partial: real closure evaluation/lazy functions and blend IO omitted; list construction modeled";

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
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "List" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Count" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Closure, name: "Closure" },
];


pub const NODE_IDNAME:&str="GeometryNodeClosureToList";
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ListItem{ pub name:String, pub socket_type:SocketType }
/// Evaluate the closure once per index in `0..count`; each output item
/// becomes one list. Negative count is an error, zero yields empty lists.
pub fn node_geo_exec(count:i32, items:&[ListItem],
    mut evaluate:impl FnMut(i32)->Vec<f64>)->Result<Vec<Vec<f64>>,&'static str>{
    if count<0{ return Err("Count must not be negative"); }
    let mut lists=vec![Vec::with_capacity(count as usize);items.len()];
    for index in 0..count{
        let values=evaluate(index);
        for (k,list) in lists.iter_mut().enumerate(){
            list.push(values.get(k).copied().unwrap_or(0.0)); } }
    Ok(lists) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn to_list(){ let items=vec![ListItem{name:"a".into(),socket_type:SocketType::Float}];
        assert_eq!(node_geo_exec(3,&items,|i|vec![i as f64*2.0]).unwrap(),vec![vec![0.0,2.0,4.0]]);
        assert!(node_geo_exec(-1,&items,|_|vec![]).is_err());
        assert_eq!(node_geo_exec(0,&items,|_|vec![]).unwrap(),vec![Vec::<f64>::new()]); }
}
