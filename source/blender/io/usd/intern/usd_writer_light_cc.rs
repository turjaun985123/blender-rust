//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_light.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_light.cc";
pub const ORIGINAL_LINES: u32 = 186;
pub const STATUS: &str = "written-partial: pxr UsdLux prim authoring, colorspace application, extent authoring";


pub const LA_LOCAL:i32=0; pub const LA_SUN:i32=1; pub const LA_SPOT:i32=2; pub const LA_AREA:i32=4;
pub const LA_AREA_SQUARE:i32=0; pub const LA_AREA_RECT:i32=1;
pub const LA_AREA_DISK:i32=4; pub const LA_AREA_ELLIPSE:i32=5;
pub const LA_USE_TEMPERATURE:i32=1<<24; pub const LA_UNNORMALIZED:i32=1<<25;
#[derive(Clone,Debug,Default)] pub struct Light{
 pub type_:i32,pub area_shape:i32,pub area_size:f32,pub area_sizey:f32,pub area_spread:f32,
 pub radius:f32,pub spotsize:f32,pub spotblend:f32,pub sun_angle:f32,
 pub energy:f32,pub exposure:f32,pub color:[f32;3],pub mode:i32,pub temperature:f32,
 pub diff_fac:f32,pub spec_fac:f32}
#[derive(Clone,Debug,Default,PartialEq)] pub struct UsdLight{
 pub prim_type:String,pub width:Option<f32>,pub height:Option<f32>,pub radius:Option<f32>,
 pub treat_as_point:Option<bool>,pub angle:Option<f32>,
 pub shaping_cone_angle:Option<f32>,pub shaping_cone_softness:Option<f32>,
 pub intensity:f32,pub exposure:f32,pub color:[f32;3],
 pub enable_color_temperature:bool,pub color_temperature:f32,
 pub diffuse:f32,pub specular:f32,pub normalize:bool,pub boundable:bool}
#[derive(Clone,Debug,Default)] pub struct UsdLightWriter{pub usd_path:String}
impl UsdLightWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path}}
 pub fn is_supported()->bool{true}
 pub fn do_write(&self,light:&Light)->UsdLight{
  let mut out=UsdLight::default();
  match light.type_{
   LA_AREA=>match light.area_shape{
    LA_AREA_RECT|LA_AREA_SQUARE=>{
     out.prim_type="RectLight".into();out.boundable=true;
     out.width=Some(light.area_size);
     out.height=Some(if light.area_shape==LA_AREA_RECT{light.area_sizey}else{light.area_size});
     out.shaping_cone_angle=Some(light.area_spread.to_degrees()/2.0);}
    LA_AREA_DISK|LA_AREA_ELLIPSE=>{
     out.prim_type="DiskLight".into();out.boundable=true;
     out.radius=Some(if light.area_shape==LA_AREA_DISK{light.area_size/2.0}
      else{(light.area_size+light.area_sizey)/4.0});
     out.shaping_cone_angle=Some(light.area_spread.to_degrees()/2.0);}
    _=>{out.prim_type="RectLight".into();out.boundable=true;}
   },
   LA_LOCAL|LA_SPOT=>{
    out.prim_type="SphereLight".into();out.boundable=true;
    out.radius=Some(light.radius);
    out.treat_as_point=Some(light.radius==0.0);
    if light.type_==LA_SPOT{
     out.shaping_cone_angle=Some(light.spotsize.to_degrees()/2.0);
     out.shaping_cone_softness=Some(light.spotblend);
    }}
   LA_SUN=>{
    out.prim_type="DistantLight".into();
    out.angle=Some((light.sun_angle/2.0).to_degrees());}
   _=>{out.prim_type="SphereLight".into();out.boundable=true;}
  }
  out.intensity=if light.type_==LA_SUN{light.energy/4.0}
   else{light.energy/std::f32::consts::PI};
  out.exposure=light.exposure;out.color=light.color;
  out.enable_color_temperature=light.mode&LA_USE_TEMPERATURE!=0;
  out.color_temperature=light.temperature;
  out.diffuse=light.diff_fac;out.specular=light.spec_fac;
  out.normalize=light.mode&LA_UNNORMALIZED==0;
  out}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn sun(){let w=UsdLightWriter::new("/L".into());
  let out=w.do_write(&Light{type_:LA_SUN,energy:8.0,sun_angle:0.1,..Default::default()});
  assert_eq!(out.prim_type,"DistantLight");assert_eq!(out.intensity,2.0);assert!(!out.boundable);}
 #[test] fn point_intensity(){let w=UsdLightWriter::new("/L".into());
  let out=w.do_write(&Light{type_:LA_LOCAL,energy:std::f32::consts::PI,..Default::default()});
  assert!((out.intensity-1.0).abs()<1e-6);assert_eq!(out.treat_as_point,Some(true));}
 #[test] fn ellipse_radius(){let w=UsdLightWriter::new("/L".into());
  let out=w.do_write(&Light{type_:LA_AREA,area_shape:LA_AREA_ELLIPSE,area_size:2.0,area_sizey:6.0,..Default::default()});
  assert_eq!(out.radius,Some(2.0));}}
