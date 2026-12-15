//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_randomize.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_randomize.cc";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,Default)] pub struct BrushSettings{
  pub use_random:bool,pub draw_random_press:f32,pub draw_random_strength:f32,pub uv_random:f32,
  pub press_at_stroke:bool,pub strength_at_stroke:bool,pub uv_at_stroke:bool,
  pub pressure_rand_press:bool,pub pressure_rand_strength:bool,pub pressure_rand_uv:bool}
/// Deterministic signed value-noise stand-in for Perlin noise, in [-1,1].
pub fn noise_signed(x:f32,y:f32)->f32{
  let hash=|ix:i32,iy:i32|->f32{let mut h=(ix.wrapping_mul(374_761_393)
    .wrapping_add(iy.wrapping_mul(668_265_263))) as u32;
    h=(h^(h>>13)).wrapping_mul(1_274_126_177);h^=h>>16;
    (h as f32/u32::MAX as f32)*2.0-1.0};
  let (ix,iy)=(x.floor() as i32,y.floor() as i32);
  let (fx,fy)=(x-ix as f32,y-iy as f32);
  let smooth=|t:f32|t*t*(3.0-2.0*t);let (sx,sy)=(smooth(fx),smooth(fy));
  let top=hash(ix,iy)+(hash(ix+1,iy)-hash(ix,iy))*sx;
  let bottom=hash(ix,iy+1)+(hash(ix+1,iy+1)-hash(ix,iy+1))*sx;
  (top+(bottom-top)*sy).clamp(-1.0,1.0)}
pub fn curve_evaluate(pressure:f32)->f32{pressure.clamp(0.0,1.0)}
fn random_factor(at_stroke:bool,stroke_factor:f32,distance:f32,use_pressure:bool,pressure:f32)->f32{
  let mut f=if at_stroke{stroke_factor}else{noise_signed(distance/20.0,stroke_factor)};
  if use_pressure{f*=curve_evaluate(pressure);}f}
fn interpolate(a:f32,b:f32,t:f32)->f32{a+(b-a)*t}
pub fn randomize_radius(s:&BrushSettings,stroke_factor:f32,distance:f32,radius:f32,pressure:f32)->f32{
  if !s.use_random||s.draw_random_press<=0.0{return radius;}
  let f=random_factor(s.press_at_stroke,stroke_factor,distance,s.pressure_rand_press,pressure);
  interpolate(radius,radius*(1.0+f),s.draw_random_press).max(0.0)}
pub fn randomize_opacity(s:&BrushSettings,stroke_factor:f32,distance:f32,opacity:f32,pressure:f32)->f32{
  if !s.use_random||s.draw_random_strength<=0.0{return opacity;}
  let f=random_factor(s.strength_at_stroke,stroke_factor,distance,s.pressure_rand_strength,pressure);
  interpolate(opacity,opacity+f,s.draw_random_strength).clamp(0.0,1.0)}
pub fn randomize_rotation(s:&BrushSettings,stroke_factor:f32,distance:f32,pressure:f32)->f32{
  if !s.use_random||s.uv_random<=0.0{return 0.0;}
  let f=random_factor(s.uv_at_stroke,stroke_factor,distance,s.pressure_rand_uv,pressure);
  interpolate(0.0,f*std::f32::consts::PI,s.uv_random)}
#[derive(Clone,Debug)] pub struct Rng(pub u64);
impl Rng{pub fn next_float(&mut self)->f32{self.0=self.0.wrapping_mul(6_364_136_223_846_793_005)
    .wrapping_add(1_442_695_040_888_963_407);
  ((self.0>>33) as f32/(1u64<<31) as f32).clamp(0.0,1.0)}}
pub fn randomize_rotation_rng(s:&BrushSettings,rng:&mut Rng,stroke_factor:f32,pressure:f32)->f32{
  if !s.use_random||s.uv_random<=0.0{return 0.0;}
  let mut f=if s.uv_at_stroke{stroke_factor}else{rng.next_float()*2.0-1.0};
  if s.pressure_rand_uv{f*=curve_evaluate(pressure);}
  interpolate(0.0,f*std::f32::consts::PI,s.uv_random)}
#[derive(Clone,Copy,Debug,Default)] pub struct ColorJitter{pub hue:f32,pub saturation:f32,pub value:f32}
pub fn rgb_to_hsv(r:f32,g:f32,b:f32)->(f32,f32,f32){
  let max=r.max(g).max(b);let min=r.min(g).min(b);let d=max-min;
  let h=if d<1e-9{0.0}else if max==r{((g-b)/d).rem_euclid(6.0)/6.0}
    else if max==g{((b-r)/d+2.0)/6.0}else{((r-g)/d+4.0)/6.0};
  (h,if max<1e-9{0.0}else{d/max},max)}
pub fn hsv_to_rgb(h:f32,s:f32,v:f32)->(f32,f32,f32){
  let h=h.rem_euclid(1.0)*6.0;let c=v*s;let x=c*(1.0-(h%2.0-1.0).abs());let m=v-c;
  let (r,g,b)=match h as i32{0=>(c,x,0.),1=>(x,c,0.),2=>(0.,c,x),3=>(0.,x,c),4=>(x,0.,c),_=>(c,0.,x)};
  (r+m,g+m,b+m)}
pub fn randomize_color(s:&BrushSettings,jitter:Option<ColorJitter>,hue_factor:f32,
    saturation_factor:f32,value_factor:f32,_distance:f32,color:[f32;4],_pressure:f32)->[f32;4]{
  if !s.use_random{return color;}let Some(j)=jitter else{return color};
  let (h,sat,v)=rgb_to_hsv(color[0],color[1],color[2]);
  let (r,g,b)=hsv_to_rgb(h+hue_factor*j.hue,
    (sat+saturation_factor*j.saturation).clamp(0.,1.),
    (v+value_factor*j.value).clamp(0.,1.));
  [r,g,b,color[3]]}
#[cfg(test)] mod tests{use super::*;
 fn settings()->BrushSettings{BrushSettings{use_random:true,draw_random_press:1.0,
   draw_random_strength:1.0,uv_random:1.0,press_at_stroke:true,strength_at_stroke:true,
   uv_at_stroke:true,..Default::default()}}
 #[test]fn disabled_passthrough(){let s=BrushSettings::default();
   assert_eq!(randomize_radius(&s,1.,0.,2.,1.),2.);assert_eq!(randomize_rotation(&s,1.,0.,1.),0.);}
 #[test]fn stroke_factor_radius(){assert_eq!(randomize_radius(&settings(),0.5,0.,2.,1.),3.);}
 #[test]fn opacity_clamped(){assert_eq!(randomize_opacity(&settings(),1.,0.,0.8,1.),1.);}
 #[test]fn noise_range(){for i in 0..50{let v=noise_signed(i as f32*0.37,i as f32*0.11);
   assert!((-1.0..=1.0).contains(&v));}}
 #[test]fn color_alpha_kept(){let c=randomize_color(&settings(),
   Some(ColorJitter{hue:0.1,saturation:0.,value:0.}),1.,0.,0.,0.,[1.,0.,0.,0.5],1.);
   assert_eq!(c[3],0.5);}}
