//! Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_image_render.cc` (upstream 7d892b4e).
//! Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_image_render.cc";
pub const ORIGINAL_LINES: u32 = 661;
pub const STATUS: &str = "written-partial: GPU immediate-mode drawing replaced by recorded draw commands; material shader/texture sampling omitted";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Mat4(pub [[f32;4];4]);
impl Mat4{pub fn identity()->Self{let mut m=[[0.0;4];4];for i in 0..4{m[i][i]=1.0;}Self(m)}
 pub fn translation(t:Vec3)->Self{let mut m=Self::identity();m.0[3][0]=t.x;m.0[3][1]=t.y;m.0[3][2]=t.z;m}
 pub fn scale(s:f32)->Self{let mut m=Self::identity();m.0[0][0]=s;m.0[1][1]=s;m.0[2][2]=s;m}
 pub fn mul(self,o:Self)->Self{let mut r=[[0.0;4];4];
   for i in 0..4{for j in 0..4{for k in 0..4{r[i][j]+=self.0[k][j]*o.0[i][k];}}}Self(r)}
 pub fn transform_point(&self,p:Vec3)->Vec3{
   let x=p.x*self.0[0][0]+p.y*self.0[1][0]+p.z*self.0[2][0]+self.0[3][0];
   let y=p.x*self.0[0][1]+p.y*self.0[1][1]+p.z*self.0[2][1]+self.0[3][1];
   let z=p.x*self.0[0][2]+p.y*self.0[1][2]+p.z*self.0[2][2]+self.0[3][2];
   let w=p.x*self.0[0][3]+p.y*self.0[1][3]+p.z*self.0[2][3]+self.0[3][3];
   if w.abs()>1e-9{Vec3::new(x/w,y/w,z/w)}else{Vec3::new(x,y,z)}}}
#[derive(Clone,Debug)] pub struct Region{pub width:i32,pub height:i32,pub view:Mat4,pub projection:Mat4}
impl Region{pub fn new(w:i32,h:i32)->Self{Self{width:w,height:h,view:Mat4::identity(),projection:Mat4::identity()}}
 pub fn reset(&mut self){self.view=Mat4::identity();self.projection=Mat4::identity();}
 pub fn aspect(&self)->f32{if self.height==0{1.0}else{self.width as f32/self.height as f32}}
 pub fn project(&self,p:Vec3)->(f32,f32,f32){let v=self.projection.mul(self.view).transform_point(p);
   ((v.x*0.5+0.5)*self.width as f32,(0.5-v.y*0.5)*self.height as f32,v.z)}
 pub fn in_front(&self,p:Vec3)->bool{self.project(p).2<1.0}}
pub fn compute_view_matrices(camera:Vec3,look_at:Vec3,fov_deg:f32,aspect:f32,near:f32,far:f32)->(Mat4,Mat4){
  // Look-at view (right-handed) + perspective projection, column-major rows as stored.
  let fwd=norm3(sub3(look_at,camera));let right=norm3(cross3(fwd,Vec3::new(0.,1.,0.)));
  let up=cross3(right,fwd);let mut view=Mat4::identity();
  view.0[0]=[right.x,up.x,-fwd.x,0.];view.0[1]=[right.y,up.y,-fwd.y,0.];
  view.0[2]=[right.z,up.z,-fwd.z,0.];
  view.0[3]=[-dot3(right,camera),-dot3(up,camera),dot3(fwd,camera),1.];
  let t=1.0/(fov_deg.to_radians()*0.5).tan();let mut proj=[[0.0;4];4];
  proj[0][0]=t/aspect.max(1e-6);proj[1][1]=t;
  proj[2][2]=(far+near)/(near-far);proj[2][3]=-1.0;proj[3][2]=2.0*far*near/(near-far);
  (view,Mat4(proj))}
fn sub3(a:Vec3,b:Vec3)->Vec3{Vec3::new(a.x-b.x,a.y-b.y,a.z-b.z)}
fn cross3(a:Vec3,b:Vec3)->Vec3{Vec3::new(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x)}
fn dot3(a:Vec3,b:Vec3)->f32{a.x*b.x+a.y*b.y+a.z*b.z}
fn norm3(a:Vec3)->Vec3{let l=dot3(a,a).sqrt();if l>1e-9{Vec3::new(a.x/l,a.y/l,a.z/l)}else{Vec3::new(0.,0.,-1.)}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Color{pub r:f32,pub g:f32,pub b:f32,pub a:f32}
impl Color{pub fn lerp(self,o:Self,t:f32)->Self{Self{r:self.r+(o.r-self.r)*t,g:self.g+(o.g-self.g)*t,
  b:self.b+(o.b-self.b)*t,a:self.a+(o.a-self.a)*t}}}
pub fn attribute_interpolate<T:Copy>(values:&[T],index:usize,factor:f32,lerp:impl Fn(T,T,f32)->T)->Option<T>{
  let a=*values.get(index)?;let b=values.get(index+1).copied().unwrap_or(a);Some(lerp(a,b,factor.clamp(0.,1.)))}
#[derive(Clone,Debug,PartialEq)] pub enum DrawCommand{
  Polyline{points:Vec<(f32,f32)>,width:f32,color:Color},
  Dots{centers:Vec<(f32,f32)>,radius:f32,color:Color},
  Circles{centers:Vec<(f32,f32)>,radius:f32,color:Color,filled:bool},
  Lines{segments:Vec<((f32,f32),(f32,f32))>,width:f32,color:Color}}
#[derive(Clone,Debug)] pub struct Stroke{pub points:Vec<Vec3>,pub radii:Vec<f32>,pub colors:Vec<Color>,
  pub opacity:f32,pub cyclic:bool,pub hidden:bool}
pub fn draw_dot(region:&Region,center:Vec3,radius_px:f32,color:Color)->DrawCommand{
  let (x,y,_)=region.project(center);DrawCommand::Dots{centers:vec![(x,y)],radius:radius_px,color}}
pub fn draw_polyline(region:&Region,points:&[Vec3],width:f32,color:Color,cyclic:bool)->DrawCommand{
  let mut pts:Vec<(f32,f32)>=points.iter().map(|p|{let(x,y,_)=region.project(*p);(x,y)}).collect();
  if cyclic&&pts.len()>2{pts.push(pts[0]);}DrawCommand::Polyline{points:pts,width,color}}
pub fn draw_circles(region:&Region,centers:&[Vec3],radius:f32,color:Color)->DrawCommand{
  DrawCommand::Circles{centers:centers.iter().map(|p|{let(x,y,_)=region.project(*p);(x,y)}).collect(),
   radius,color,filled:false}}
pub fn draw_lines(region:&Region,pairs:&[(Vec3,Vec3)],width:f32,color:Color)->DrawCommand{
  DrawCommand::Lines{segments:pairs.iter().map(|(a,b)|{let(x1,y1,_)=region.project(*a);
    let(x2,y2,_)=region.project(*b);((x1,y1),(x2,y2))}).collect(),width,color}}
/// Tessellate a stroke into screen-space polyline + joint dots; width from mean radius.
pub fn draw_grease_pencil_stroke(region:&Region,stroke:&Stroke,pixels_per_unit:f32)->Vec<DrawCommand>{
  if stroke.hidden||stroke.points.is_empty()||stroke.opacity<=0.0{return Vec::new();}
  let mean_r=if stroke.radii.is_empty(){0.01}else{stroke.radii.iter().sum::<f32>()/stroke.radii.len() as f32};
  let width=(mean_r*2.0*pixels_per_unit).max(1.0);
  let mut color=stroke.colors.first().copied().unwrap_or(Color{r:0.,g:0.,b:0.,a:1.});
  color.a*=stroke.opacity.clamp(0.,1.);
  if stroke.points.len()==1{return vec![draw_dot(region,stroke.points[0],width*0.5,color)];}
  let mut cmds=vec![draw_polyline(region,&stroke.points,width,color,stroke.cyclic)];
  // Round joints at sharp corners.
  let mut joints=Vec::new();
  for i in 1..stroke.points.len()-1{
    let a=sub3(stroke.points[i],stroke.points[i-1]);let b=sub3(stroke.points[i+1],stroke.points[i]);
    let (la,lb)=(dot3(a,a).sqrt(),dot3(b,b).sqrt());
    if la>1e-9&&lb>1e-9&&dot3(a,b)/(la*lb)<0.7{joints.push(stroke.points[i]);}}
  if !joints.is_empty(){cmds.push(draw_circles(region,&joints,width*0.5,color));}
  cmds}
pub fn draw_grease_pencil_strokes(region:&Region,strokes:&[Stroke],ppu:f32)->Vec<DrawCommand>{
  strokes.iter().flat_map(|s|draw_grease_pencil_stroke(region,s,ppu)).collect()}
pub fn raster_bounds(cmds:&[DrawCommand])->Option<(f32,f32,f32,f32)>{
  let mut b:Option<(f32,f32,f32,f32)>=None;
  let mut eat=|x:f32,y:f32|{b=Some(match b{None=>(x,y,x,y),
    Some((a,c,d,e))=>(a.min(x),c.min(y),d.max(x),e.max(y))});};
  for c in cmds{match c{
    DrawCommand::Polyline{points,..}=>points.iter().for_each(|p|eat(p.0,p.1)),
    DrawCommand::Dots{centers,..}|DrawCommand::Circles{centers,..}=>centers.iter().for_each(|p|eat(p.0,p.1)),
    DrawCommand::Lines{segments,..}=>segments.iter().for_each(|s|{eat(s.0.0,s.0.1);eat(s.1.0,s.1.1);}),}}
  b}
#[cfg(test)] mod tests{use super::*;
 #[test]fn identity_project(){let r=Region::new(200,100);assert_eq!(r.project(Vec3::new(0.,0.,0.)),(100.,50.,0.));}
 #[test]fn mat_mul_identity(){let m=Mat4::translation(Vec3::new(1.,2.,3.));
   assert_eq!(m.mul(Mat4::identity()).transform_point(Vec3::new(0.,0.,0.)),Vec3::new(1.,2.,3.));}
 #[test]fn stroke_commands(){let r=Region::new(100,100);
   let s=Stroke{points:vec![Vec3::default(),Vec3::new(0.5,0.,0.)],radii:vec![0.05,0.05],
     colors:vec![Color{r:1.,g:0.,b:0.,a:1.}],opacity:0.5,cyclic:false,hidden:false};
   let c=draw_grease_pencil_stroke(&r,&s,100.);assert_eq!(c.len(),1);
   if let DrawCommand::Polyline{width,color,..}=&c[0]{assert!(*width>9.9);assert_eq!(color.a,0.5);}else{panic!()}}
 #[test]fn hidden_skipped(){let r=Region::new(10,10);
   let s=Stroke{points:vec![Vec3::default()],radii:vec![],colors:vec![],opacity:1.,cyclic:false,hidden:true};
   assert!(draw_grease_pencil_stroke(&r,&s,10.).is_empty());}}
