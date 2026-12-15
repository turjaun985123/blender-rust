//! Bounding Box: min/max and enclosing cube corners.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_bounding_box.cc";
pub const ORIGINAL_LINES: u32 = 97;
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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Geometry, name: "Geometry" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Use Radius" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Geometry, name: "Bounding Box" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Vector, name: "Min" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Vector, name: "Max" },
];


pub const NODE_IDNAME:&str="GeometryNodeBoundBox";
#[derive(Clone,Debug,PartialEq)]
pub struct BoundingBox{ pub min:Vec3, pub max:Vec3, pub corners:[Vec3;8] }
/// Bounds over points, optionally expanded by per-point radius. Empty
/// input yields a degenerate box at the origin.
pub fn node_geo_exec(points:&[Vec3], radii:&[f32], use_radius:bool)->BoundingBox{
    let mut min=[f32::INFINITY;3]; let mut max=[f32::NEG_INFINITY;3];
    for (i,p) in points.iter().enumerate(){
        let r=if use_radius{radii.get(i).copied().unwrap_or(0.0).abs()}else{0.0};
        for c in 0..3{ min[c]=min[c].min(p[c]-r); max[c]=max[c].max(p[c]+r); } }
    if points.is_empty(){ min=[0.0;3]; max=[0.0;3]; }
    let corners=std::array::from_fn(|i|[
        if i&1==0{min[0]}else{max[0]},
        if i&2==0{min[1]}else{max[1]},
        if i&4==0{min[2]}else{max[2]}]);
    BoundingBox{min,max,corners} }
pub fn box_dimensions(b:&BoundingBox)->Vec3{ v_sub(b.max,b.min) }
pub fn box_center(b:&BoundingBox)->Vec3{ v_scale(v_add(b.min,b.max),0.5) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn bbox(){ let b=node_geo_exec(&[[0.0,0.0,0.0],[2.0,1.0,-1.0]],&[0.5,0.0],true);
        assert_eq!(b.min,[-0.5,-0.5,-1.0]); assert_eq!(b.max,[2.0,1.0,0.5]);
        assert_eq!(node_geo_exec(&[],&[],false).max,[0.0;3]); }
}
