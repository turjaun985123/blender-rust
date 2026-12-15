//! Cluster by Connected: connected components within a distance.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_cluster_by_connected.cc";
pub const ORIGINAL_LINES: u32 = 169;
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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Vector, name: "Position" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Float, name: "Distance" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Int, name: "Cluster ID" },
];


pub const NODE_IDNAME:&str="GeometryNodeClusterByConnected";
/// Union-find clustering: selected points within `distance` of each other
/// (transitively) share a cluster ID, assigned in first-seen order.
/// Unselected points get -1.
pub fn node_geo_exec(positions:&[Vec3], selection:&[bool], distance:f32)->Vec<i32>{
    let n=positions.len();
    let mut parent:Vec<usize>=(0..n).collect();
    fn find(p:&mut [usize],mut x:usize)->usize{
        while p[x]!=x{ let nxt=p[x]; p[x]=p[nxt]; x=nxt; } x }
    let d2=distance.max(0.0)*distance.max(0.0);
    for i in 0..n{ if !selection.get(i).copied().unwrap_or(true){continue;}
        for j in i+1..n{ if !selection.get(j).copied().unwrap_or(true){continue;}
            if v_dot(v_sub(positions[i],positions[j]),v_sub(positions[i],positions[j]))<=d2{
                let (a,b)=(find(&mut parent,i),find(&mut parent,j));
                if a!=b{parent[b]=a;} } } }
    let mut ids:Vec<(usize,i32)>=Vec::new(); let mut out=vec![-1;n];
    for i in 0..n{ if !selection.get(i).copied().unwrap_or(true){continue;}
        let root=find(&mut parent,i);
        let id=match ids.iter().find(|x|x.0==root){Some(x)=>x.1,
            None=>{let id=ids.len() as i32; ids.push((root,id)); id}};
        out[i]=id; }
    out }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn cluster(){ let p=[[0.0,0.0,0.0],[0.5,0.0,0.0],[5.0,0.0,0.0],[5.4,0.0,0.0]];
        assert_eq!(node_geo_exec(&p,&[true;4],1.0),vec![0,0,1,1]);
        assert_eq!(node_geo_exec(&p,&[true,false,true,true],1.0),vec![0,-1,1,1]); }
}
