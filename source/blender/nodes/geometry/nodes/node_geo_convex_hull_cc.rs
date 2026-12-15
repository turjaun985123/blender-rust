//! Convex Hull of input points (2D projection model).
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_convex_hull.cc";
pub const ORIGINAL_LINES: u32 = 301;
pub const STATUS: &str = "written-partial: Bullet 3D hull and grease-pencil hull omitted; 2D hull projection modeled";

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
    SocketDef { direction: Direction::Output, socket_type: SocketType::Geometry, name: "Convex Hull" },
];


pub const NODE_IDNAME:&str="GeometryNodeConvexHull";
fn cross2(o:Vec3,a:Vec3,b:Vec3)->f32{
    (a[0]-o[0])*(b[1]-o[1])-(a[1]-o[1])*(b[0]-o[0]) }
/// Monotone-chain hull in the XY plane (z carried from source points).
/// Collinear interior points are removed; fewer than 3 distinct points
/// return the distinct input. Output is counter-clockwise, no repeat of
/// the first point.
pub fn compute_hull(points:&[Vec3])->Vec<Vec3>{
    let mut pts:Vec<Vec3>=Vec::new();
    for p in points{ if !pts.contains(p){pts.push(*p);} }
    pts.sort_by(|a,b|a[0].partial_cmp(&b[0]).unwrap_or(std::cmp::Ordering::Equal)
        .then(a[1].partial_cmp(&b[1]).unwrap_or(std::cmp::Ordering::Equal)));
    if pts.len()<3{ return pts; }
    let mut lower:Vec<Vec3>=Vec::new();
    for p in &pts{ while lower.len()>=2&&
        cross2(lower[lower.len()-2],lower[lower.len()-1],*p)<=0.0{lower.pop();}
        lower.push(*p); }
    let mut upper:Vec<Vec3>=Vec::new();
    for p in pts.iter().rev(){ while upper.len()>=2&&
        cross2(upper[upper.len()-2],upper[upper.len()-1],*p)<=0.0{upper.pop();}
        upper.push(*p); }
    lower.pop(); upper.pop(); lower.extend(upper); lower }
pub fn hull_area(hull:&[Vec3])->f32{
    let mut a=0.0; for i in 0..hull.len(){
        let (p,q)=(hull[i],hull[(i+1)%hull.len()]); a+=p[0]*q[1]-q[0]*p[1]; }
    (a*0.5).abs() }
pub fn node_geo_exec(points:&[Vec3])->Vec<Vec3>{ compute_hull(points) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn hull(){ let pts=[[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],
            [0.0,1.0,0.0],[0.5,0.5,0.0]];
        let h=node_geo_exec(&pts); assert_eq!(h.len(),4);
        assert!((hull_area(&h)-1.0).abs()<1e-6);
        assert_eq!(node_geo_exec(&[[0.0;3],[0.0;3]]).len(),1); }
}
