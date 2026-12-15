//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_camera.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_camera.cc";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written-partial: pxr UsdGeomCamera authoring, evaluated scene/render settings access, sparse value writer";


pub const CAM_PERSP:i32=0;
pub const CAMERA_SENSOR_FIT_AUTO:i32=0;
pub const CAMERA_SENSOR_FIT_HOR:i32=1;
pub const CAMERA_SENSOR_FIT_VERT:i32=2;
pub const CAM_DOF_ENABLED:i32=1;
pub fn camera_sensor_fit(fit:i32,sizex:f32,sizey:f32)->i32{
 if fit==CAMERA_SENSOR_FIT_AUTO{if sizex>=sizey{CAMERA_SENSOR_FIT_HOR}else{CAMERA_SENSOR_FIT_VERT}}else{fit}}
pub fn camera_sensor_size(fit:i32,sensor_x:f32,sensor_y:f32)->f32{
 if fit==CAMERA_SENSOR_FIT_VERT{sensor_y}else{sensor_x}}
#[derive(Clone,Debug,Default)] pub struct Camera{
 pub type_:i32,pub lens:f32,pub sensor_x:f32,pub sensor_y:f32,pub sensor_fit:i32,
 pub shiftx:f32,pub shifty:f32,pub clip_start:f32,pub clip_end:f32,
 pub dof_flag:i32,pub dof_aperture_fstop:f32}
#[derive(Clone,Debug,Default)] pub struct RenderData{pub xsch:i32,pub ysch:i32,pub xasp:f32,pub yasp:f32}
/// Returns (sensor_size, aperture_x, aperture_y) in millimeters.
pub fn camera_sensor_size_for_render(camera:&Camera,rd:&RenderData)->(f32,f32,f32){
 let sizex=rd.xsch as f32*rd.xasp;
 let sizey=rd.ysch as f32*rd.yasp;
 let fit=camera_sensor_fit(camera.sensor_fit,sizex,sizey);
 let sensor=camera_sensor_size(camera.sensor_fit,camera.sensor_x,camera.sensor_y);
 match fit{
  CAMERA_SENSOR_FIT_HOR=>(sensor,sensor,sensor*sizey/sizex),
  CAMERA_SENSOR_FIT_VERT=>(sensor,sensor*sizex/sizey,sensor),
  _=>(sensor,sensor,sensor),
 }}
#[derive(Clone,Debug,Default,PartialEq)] pub struct UsdCamera{
 pub projection:String,pub focal_length:f32,pub horizontal_aperture:f32,pub vertical_aperture:f32,
 pub horizontal_aperture_offset:f32,pub vertical_aperture_offset:f32,
 pub clipping_range:[f32;2],pub f_stop:f32,pub focus_distance:Option<f32>}
#[derive(Clone,Debug,Default)] pub struct UsdCameraWriter{pub usd_path:String}
impl UsdCameraWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path}}
 pub fn is_supported(camera:&Camera)->bool{camera.type_==CAM_PERSP}
 /// USD camera lengths are in tenths of a stage unit:
 /// tenth_unit_to_mm = 100 * meters_per_unit * unit_scale_length.
 pub fn do_write(&self,camera:&Camera,rd:&RenderData,meters_per_unit:f64,
  unit_scale_length:f32,focus_distance:f32)->UsdCamera{
  let unit_scale=(1.0/meters_per_unit) as f32;
  let tenth_unit_to_mm=(100.0*meters_per_unit) as f32*unit_scale_length;
  let (sensor,ap_x,ap_y)=camera_sensor_size_for_render(camera,rd);
  let dof=camera.dof_flag&CAM_DOF_ENABLED!=0;
  UsdCamera{
   projection:"perspective".into(),
   focal_length:camera.lens/tenth_unit_to_mm,
   horizontal_aperture:ap_x/tenth_unit_to_mm,
   vertical_aperture:ap_y/tenth_unit_to_mm,
   horizontal_aperture_offset:sensor*camera.shiftx/tenth_unit_to_mm,
   vertical_aperture_offset:sensor*camera.shifty/tenth_unit_to_mm,
   clipping_range:[camera.clip_start*unit_scale,camera.clip_end*unit_scale],
   f_stop:if dof{camera.dof_aperture_fstop}else{0.0},
   focus_distance:if dof{Some(focus_distance*unit_scale)}else{None},
  }}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn aperture(){let cam=Camera{type_:CAM_PERSP,lens:50.0,sensor_x:36.0,sensor_y:24.0,
   sensor_fit:CAMERA_SENSOR_FIT_AUTO,clip_start:0.1,clip_end:100.0,..Default::default()};
  let rd=RenderData{xsch:1920,ysch:1080,xasp:1.0,yasp:1.0};
  let w=UsdCameraWriter::new("/Cam".into());
  let out=w.do_write(&cam,&rd,1.0,1.0,10.0);
  assert!((out.focal_length-0.5).abs()<1e-6);
  assert!((out.horizontal_aperture-0.36).abs()<1e-6);
  assert!((out.vertical_aperture-0.36*1080.0/1920.0).abs()<1e-6);
  assert_eq!(out.f_stop,0.0);}}
