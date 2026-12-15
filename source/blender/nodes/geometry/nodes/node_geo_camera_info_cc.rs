//! Camera Info: projection/sensor/shift/clip parameters.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_camera_info.cc";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial: depsgraph camera evaluation and compositor operation omitted; parameter math modeled";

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
    SocketDef { direction: Direction::Output, socket_type: SocketType::Matrix, name: "Projection Matrix" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Focal Length" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Vector, name: "Sensor" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Vector, name: "Shift" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Clip Start" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Clip End" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Focus Distance" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Bool, name: "Is Orthographic" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Orthographic Scale" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Object, name: "Camera" },
];


pub const NODE_IDNAME:&str="GeometryNodeCameraInfo";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SensorFit{ Auto, Horizontal, Vertical }
#[derive(Clone,Debug,PartialEq)]
pub struct Camera{ pub focal_length:f32, pub sensor_width:f32, pub sensor_height:f32,
    pub sensor_fit:SensorFit, pub shift_x:f32, pub shift_y:f32, pub clip_start:f32,
    pub clip_end:f32, pub focus_distance:f32, pub is_orthographic:bool,
    pub orthographic_scale:f32 }
impl Default for Camera{fn default()->Self{Self{focal_length:50.0,sensor_width:36.0,
    sensor_height:24.0,sensor_fit:SensorFit::Auto,shift_x:0.0,shift_y:0.0,
    clip_start:0.1,clip_end:100.0,focus_distance:10.0,is_orthographic:false,
    orthographic_scale:6.0}}}
#[derive(Clone,Debug,PartialEq)]
pub struct CameraInfo{ pub projection_matrix:[[f32;4];4], pub focal_length:f32,
    pub sensor:Vec3, pub shift:Vec3, pub clip_start:f32, pub clip_end:f32,
    pub focus_distance:f32, pub is_orthographic:bool, pub orthographic_scale:f32 }
pub fn effective_sensor_fit(cam:&Camera, aspect:f32)->SensorFit{
    match cam.sensor_fit{ SensorFit::Auto=>
        if aspect>=1.0{SensorFit::Horizontal}else{SensorFit::Vertical},
        f=>f } }
pub fn compute_sensor_size(cam:&Camera, aspect:f32)->(f32,f32){
    match effective_sensor_fit(cam,aspect){
        SensorFit::Horizontal=>(cam.sensor_width, cam.sensor_width/aspect.max(1e-6)),
        _=>(cam.sensor_height*aspect, cam.sensor_height) } }
pub fn compute_lens_shift(cam:&Camera, aspect:f32)->(f32,f32){
    let (w,h)=compute_sensor_size(cam,aspect);
    (cam.shift_x*w, cam.shift_y*h) }
/// Perspective or orthographic projection (column-major style rows here).
pub fn get_camera_parameters(cam:&Camera, aspect:f32)->CameraInfo{
    let (sw,sh)=compute_sensor_size(cam,aspect);
    let (near,far)=(cam.clip_start.max(1e-6),cam.clip_end.max(cam.clip_start+1e-6));
    let proj=if cam.is_orthographic{
        let s=cam.orthographic_scale.max(1e-6);
        [[2.0/(s*aspect),0.0,0.0,0.0],[0.0,2.0/s,0.0,0.0],
         [0.0,0.0,-2.0/(far-near),-(far+near)/(far-near)],[0.0,0.0,0.0,1.0]]
    } else {
        let fx=2.0*cam.focal_length/sw.max(1e-6);
        let fy=2.0*cam.focal_length/sh.max(1e-6);
        [[fx,0.0,-2.0*cam.shift_x,0.0],[0.0,fy,-2.0*cam.shift_y,0.0],
         [0.0,0.0,-(far+near)/(far-near),-2.0*far*near/(far-near)],[0.0,0.0,-1.0,0.0]]
    };
    let (sx,sy)=compute_lens_shift(cam,aspect);
    CameraInfo{projection_matrix:proj,focal_length:cam.focal_length,
        sensor:[sw,sh,0.0],shift:[sx,sy,0.0],clip_start:cam.clip_start,
        clip_end:cam.clip_end,focus_distance:cam.focus_distance,
        is_orthographic:cam.is_orthographic,orthographic_scale:cam.orthographic_scale} }
pub fn node_geo_exec(camera:Option<&Camera>, aspect:f32)->Result<CameraInfo,&'static str>{
    match camera{Some(c)=>Ok(get_camera_parameters(c,aspect)),
        None=>Err("Object is not a camera")} }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn camera(){ let cam=Camera::default();
        let info=node_geo_exec(Some(&cam),16.0/9.0).unwrap();
        assert_eq!(info.sensor[0],36.0); assert!(!info.is_orthographic);
        assert!(info.projection_matrix[0][0]>0.0);
        assert!(node_geo_exec(None,1.0).is_err()); }
}
