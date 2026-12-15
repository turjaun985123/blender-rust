//! Fillet Curve: round poly-spline corners.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_curve_fillet.cc";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str = "written-partial: bezier handle filleting and grease-pencil path omitted; poly fillet modeled";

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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Geometry, name: "Curve" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Geometry, name: "Curve" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Float, name: "Radius" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Limit Radius" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Menu, name: "Mode" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Count" },
];


pub const NODE_IDNAME:&str="GeometryNodeFilletCurve";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FilletMode{ Bezier, Poly }
#[derive(Clone,Debug,PartialEq)]
pub struct Properties{ pub mode:FilletMode }
impl Default for Properties{fn default()->Self{Self{mode:FilletMode::Bezier}}}
/// Poly fillet: each interior corner is replaced by `count` points along
/// the arc between the points at `radius` along both adjacent segments.
/// Limit Radius clamps the radius to half the shorter adjacent segment;
/// without it, oversized radii clamp to the full segment. Endpoints of
/// open splines are kept.
pub fn fillet_curve(points:&[Vec3], radius:f32, limit_radius:bool, count:i32)->Vec<Vec3>{
    if points.len()<3||radius<=0.0{ return points.to_vec(); }
    let segments=count.max(1) as usize;
    let mut out=vec![points[0]];
    for i in 1..points.len()-1{
        let (prev,cur,next)=(points[i-1],points[i],points[i+1]);
        let d1=v_len(v_sub(cur,prev)); let d2=v_len(v_sub(next,cur));
        let cap=if limit_radius{(d1.min(d2)*0.5).max(0.0)}else{d1.min(d2)};
        let r=radius.min(cap);
        if r<=1e-6{ out.push(cur); continue; }
        let a=v_add(cur,v_scale(v_norm(v_sub(prev,cur)),r));
        let b=v_add(cur,v_scale(v_norm(v_sub(next,cur)),r));
        for s in 0..=segments{
            let t=s as f32/segments as f32;
            // Quadratic bezier through the corner as control point.
            let p=v_add(v_add(v_scale(a,(1.0-t)*(1.0-t)),v_scale(cur,2.0*(1.0-t)*t)),
                v_scale(b,t*t));
            out.push(p); } }
    out.push(points[points.len()-1]);
    out }
pub fn node_geo_exec(splines:&[Vec<Vec3>], radius:f32, limit_radius:bool,
    count:i32)->Vec<Vec<Vec3>>{
    splines.iter().map(|s|fillet_curve(s,radius,limit_radius,count)).collect() }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn fillet(){ let pts=[[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0]];
        let out=fillet_curve(&pts,0.25,true,2);
        assert_eq!(out.len(),2+3); assert_eq!(out[0],[0.0;3]);
        assert_eq!(out[out.len()-1],[1.0,1.0,0.0]);
        assert_eq!(fillet_curve(&pts,0.0,true,2).len(),3); }
}
