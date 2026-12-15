//! Curve Primitive Arc: radius and three-points modes.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_curve_primitive_arc.cc";
pub const ORIGINAL_LINES: u32 = 391;
pub const STATUS: &str = "written-partial: bezier arc construction from three points simplified to sampled poly arc; real curve component omitted";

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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Resolution" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Vector, name: "Start" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Vector, name: "Middle" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Vector, name: "End" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Float, name: "Radius" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Float, name: "Start Angle" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Float, name: "Sweep Angle" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Float, name: "Offset Angle" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Connect Center" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Invert Arc" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Geometry, name: "Curve" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Vector, name: "Center" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Vector, name: "Normal" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Radius" },
];


pub const NODE_IDNAME:&str="GeometryNodeCurveArc";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ArcMode{ Points, Radius }
#[derive(Clone,Debug,PartialEq)]
pub struct Properties{ pub mode:ArcMode }
impl Default for Properties{fn default()->Self{Self{mode:ArcMode::Radius}}}
#[derive(Clone,Debug,PartialEq)]
pub struct ArcResult{ pub points:Vec<Vec3>, pub center:Vec3, pub normal:Vec3,
    pub radius:f32 }
pub fn rotate_vector_around_axis(v:Vec3, axis:Vec3, angle:f32)->Vec3{
    let k=v_norm(axis); let (c,s)=(angle.cos(),angle.sin());
    v_add(v_add(v_scale(v,c),v_scale(v_cross(k,v),s)),
        v_scale(k,v_dot(k,v)*(1.0-c))) }
/// Radius mode: arc in the XY plane from start angle, sweeping
/// `sweep_angle` (inverted flips the sweep direction), rotated by the
/// offset angle. Connect Center prepends/appends the center point.
pub fn create_arc_curve_from_radius(resolution:i32, radius:f32, start_angle:f32,
    sweep_angle:f32, offset_angle:f32, connect_center:bool, invert_arc:bool)->ArcResult{
    let n=resolution.max(2) as usize;
    let sweep=if invert_arc{-sweep_angle}else{sweep_angle};
    let mut points:Vec<Vec3>=(0..n).map(|i|{
        let t=if n>1{i as f32/(n-1) as f32}else{0.0};
        let a=start_angle+offset_angle+sweep*t;
        [radius*a.cos(),radius*a.sin(),0.0] }).collect();
    if connect_center{ points.insert(0,[0.0;3]); points.push([0.0;3]); }
    ArcResult{points,center:[0.0;3],normal:[0.0,0.0,1.0],radius:radius.abs()} }
/// Points mode: circle through start/middle/end (circumcenter), sampled
/// from start to end passing through middle. Collinear points fall back
/// to the straight start-end segment.
pub fn create_arc_curve_from_points(resolution:i32, start:Vec3, middle:Vec3,
    end:Vec3, connect_center:bool, invert_arc:bool)->ArcResult{
    let n=resolution.max(2) as usize;
    let ab=v_sub(middle,start); let ac=v_sub(end,start);
    let normal_raw=v_cross(ab,ac);
    if v_len(normal_raw)<1e-8{
        let points=(0..n).map(|i|{let t=i as f32/(n-1) as f32;
            v_add(start,v_scale(v_sub(end,start),t))}).collect();
        return ArcResult{points,center:v_scale(v_add(start,end),0.5),
            normal:[0.0,0.0,1.0],radius:v_len(v_sub(end,start))*0.5}; }
    let normal=v_norm(normal_raw);
    // Circumcenter via perpendicular-bisector intersection in the plane.
    let u=v_norm(ab); let v=v_cross(normal,u);
    let bx=v_dot(ab,u); let cx=v_dot(ac,u); let cy=v_dot(ac,v);
    let d=2.0*(bx*cy);
    let center=if d.abs()<1e-8{ v_scale(v_add(start,end),0.5) } else {
        let _=d;
        let ox=bx*0.5;
        let oy=((cx*cx+cy*cy)-2.0*cx*ox)/(2.0*cy.max(1e-8));
        v_add(start,v_add(v_scale(u,ox),v_scale(v,oy))) };
    let radius=v_len(v_sub(start,center));
    let a0=v_sub(start,center); let a1=v_sub(end,center); let am=v_sub(middle,center);
    let angle_to=|p:Vec3|{ let x=v_dot(p,v_norm(a0));
        let y=v_dot(p,v_cross(normal,v_norm(a0))); y.atan2(x) };
    let mut sweep=angle_to(a1); let mid=angle_to(am);
    if sweep<0.0{sweep+=std::f32::consts::TAU;}
    let mut mid_norm=mid; if mid_norm<0.0{mid_norm+=std::f32::consts::TAU;}
    if mid_norm>sweep{ sweep-=std::f32::consts::TAU; }
    if invert_arc{ sweep=if sweep>0.0{sweep-std::f32::consts::TAU}
        else{sweep+std::f32::consts::TAU}; }
    let mut points:Vec<Vec3>=(0..n).map(|i|{
        let t=i as f32/(n-1) as f32;
        v_add(center,rotate_vector_around_axis(a0,normal,sweep*t)) }).collect();
    if connect_center{ points.insert(0,center); points.push(center); }
    ArcResult{points,center,normal,radius} }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn arc(){ let r=create_arc_curve_from_radius(5,2.0,0.0,
            std::f32::consts::FRAC_PI_2,0.0,false,false);
        assert_eq!(r.points.len(),5);
        assert!((r.points[0][0]-2.0).abs()<1e-5);
        assert!((r.points[4][1]-2.0).abs()<1e-5);
        let p=create_arc_curve_from_points(9,[1.0,0.0,0.0],[0.0,1.0,0.0],
            [-1.0,0.0,0.0],false,false);
        assert!((p.radius-1.0).abs()<1e-4);
        assert!(p.points.iter().all(|q|(v_len(*q)-1.0).abs()<1e-4)); }
}
