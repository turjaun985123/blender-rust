//! Cluster by Distance: greedy leader clustering within groups.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_cluster_by_distance.cc";
pub const ORIGINAL_LINES: u32 = 199;
pub const STATUS: &str = "written";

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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Selection" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Group ID" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Vector, name: "Position" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Float, name: "Distance" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Int, name: "Cluster ID" },
];


pub const NODE_IDNAME:&str="GeometryNodeClusterByDistance";
/// Greedy clustering: each selected point joins the first existing cluster
/// (same group) whose leader is within `distance`, else starts a new
/// cluster as leader. Unselected points get -1. Cluster IDs are global,
/// assigned in creation order.
pub fn node_geo_exec(positions:&[Vec3], selection:&[bool], group_id:&[i32],
    distance:f32)->Vec<i32>{
    let d=distance.max(0.0);
    let mut leaders:Vec<(i32,Vec3,i32)>=Vec::new(); // group, leader pos, cluster id
    let mut out=vec![-1;positions.len()];
    for (i,p) in positions.iter().enumerate(){
        if !selection.get(i).copied().unwrap_or(true){continue;}
        let g=group_id.get(i).copied().unwrap_or(0);
        match leaders.iter().find(|l|l.0==g&&v_len(v_sub(*p,l.1))<=d){
            Some(l)=>out[i]=l.2,
            None=>{ let id=leaders.len() as i32; leaders.push((g,*p,id)); out[i]=id; }
        } }
    out }
pub fn set_no_cluster_value(out:&mut [i32], selection:&[bool]){
    for (i,v) in out.iter_mut().enumerate(){
        if !selection.get(i).copied().unwrap_or(true){*v=-1;} } }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn cluster(){ let p=[[0.0,0.0,0.0],[0.5,0.0,0.0],[2.0,0.0,0.0],[0.2,0.0,0.0]];
        // Same group: 0,1,3 together; different group for last point splits it.
        assert_eq!(node_geo_exec(&p,&[true;4],&[0,0,0,0],1.0),vec![0,0,1,0]);
        assert_eq!(node_geo_exec(&p,&[true;4],&[0,0,0,7],1.0),vec![0,0,1,2]); }
}
