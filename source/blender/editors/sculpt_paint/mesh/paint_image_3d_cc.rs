//! 3D texture paint: brush bounds, pixel blending, paint/mask/smear brushes.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_image_3d.cc";
pub const ORIGINAL_LINES: u32 = 2353;
pub const STATUS: &str = "written-partial: PBVH pixel nodes, KD-tree seam search, OCIO processors and threading as stand-in buffers";

pub type Vec3=[f32;3];pub type Vec4=[f32;4];
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn length(a:Vec3)->f32{dot(a,a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);if l>0.0{scale(a,1.0/l)}else{[0.0;3]}}
pub const SCRATCH_TILE_BITS:i32=6;pub const SCRATCH_TILE_SIZE:i32=64;
pub const SCRATCH_TILE_AREA:i32=4096;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum FalloffShape{Sphere,Tube}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum BlendMode{Mix,EraseAlpha,AddAlpha,Other}
pub fn isect_aabb_aabb_v2(a_min:[f32;2],a_max:[f32;2],b_min:[f32;2],b_max:[f32;2])->bool{
 a_min[0]<=b_max[0]&&b_min[0]<=a_max[0]&&a_min[1]<=b_max[1]&&b_min[1]<=a_max[1]}
pub fn isect_aabb_aabb_v3(a_min:Vec3,a_max:Vec3,b_min:Vec3,b_max:Vec3)->bool{
 (0..3).all(|i|a_min[i]<=b_max[i]&&b_min[i]<=a_max[i])}
#[derive(Clone,Debug)]
pub struct BrushBounds{pub shape:FalloffShape,pub sphere_min:Vec3,pub sphere_max:Vec3,
 pub location:Vec3,pub plane_x:Vec3,pub plane_y:Vec3,
 pub view_min:[f32;2],pub view_max:[f32;2]}
impl BrushBounds{pub fn new(shape:FalloffShape,center:Vec3,radius:f32,view_normal:Vec3)->Self{
  let mut b=Self{shape,sphere_min:sub(center,[radius;3]),sphere_max:add(center,[radius;3]),
   location:center,plane_x:[0.0;3],plane_y:[0.0;3],
   view_min:[-radius;2],view_max:[radius;2]};
  if shape==FalloffShape::Tube{
   // orthogonal(view_normal) stand-in
   let seed=if view_normal[0].abs()<0.9{[1.0,0.0,0.0]}else{[0.0,1.0,0.0]};
   b.plane_x=normalize(cross(view_normal,seed));
   b.plane_y=cross(view_normal,b.plane_x);}
  b}
 pub fn project_2d(&self,p:Vec3)->[f32;2]{let o=sub(p,self.location);
  [dot(o,self.plane_x),dot(o,self.plane_y)]}
 pub fn intersects_triangle(&self,p0:Vec3,p1:Vec3,p2:Vec3)->bool{match self.shape{
  FalloffShape::Sphere=>{let mut mn=p0;let mut mx=p0;
   for p in[p1,p2]{for i in 0..3{mn[i]=mn[i].min(p[i]);mx[i]=mx[i].max(p[i]);}}
   isect_aabb_aabb_v3(self.sphere_min,self.sphere_max,mn,mx)}
  FalloffShape::Tube=>{let mut mn=self.project_2d(p0);let mut mx=mn;
   for p in[p1,p2]{let q=self.project_2d(p);
    for i in 0..2{mn[i]=mn[i].min(q[i]);mx[i]=mx[i].max(q[i]);}}
   isect_aabb_aabb_v2(self.view_min,self.view_max,mn,mx)}}}
 pub fn intersects_bounds(&self,mn:Vec3,mx:Vec3)->bool{match self.shape{
  FalloffShape::Sphere=>isect_aabb_aabb_v3(self.sphere_min,self.sphere_max,mn,mx),
  FalloffShape::Tube=>{let mut pmn=[f32::MAX;2];let mut pmx=[f32::MIN;2];
   for x in[mn[0],mx[0]]{for y in[mn[1],mx[1]]{for z in[mn[2],mx[2]]{
    let q=self.project_2d([x,y,z]);
    for i in 0..2{pmn[i]=pmn[i].min(q[i]);pmx[i]=pmx[i].max(q[i]);}}}}
   isect_aabb_aabb_v2(self.view_min,self.view_max,pmn,pmx)}}}}
pub fn apply_selection_filter(select_poly:&[bool],tri_faces:&[usize],brush_test:&mut[bool]){
 for i in 0..brush_test.len(){brush_test[i]&=select_poly[tri_faces[i]];}}
#[derive(Clone,Copy,Debug)]
pub struct PaintBlendSettings{pub brush_alpha:f32,pub blend_mode:BlendMode,pub lock_alpha:bool}
impl PaintBlendSettings{pub fn new(brush_alpha:f32,blend_mode:BlendMode,lock_alpha_flag:bool)->Self{
 Self{brush_alpha,blend_mode,
  lock_alpha:lock_alpha_flag&&!matches!(blend_mode,BlendMode::EraseAlpha|BlendMode::AddAlpha)}}}
pub fn blend_mix(dst:Vec4,paint:Vec4)->Vec4{let a=paint[3].clamp(0.0,1.0);
 [dst[0]*(1.0-a)+paint[0],dst[1]*(1.0-a)+paint[1],dst[2]*(1.0-a)+paint[2],
  dst[3]*(1.0-a)+paint[3]]}
pub fn paint_blend_pixel(brush_color:Vec4,settings:&PaintBlendSettings,
 factor:f32,color:Vec4)->Vec4{
 let paint=[brush_color[0]*factor*settings.brush_alpha,
  brush_color[1]*factor*settings.brush_alpha,
  brush_color[2]*factor*settings.brush_alpha,
  brush_color[3]*factor*settings.brush_alpha];
 let mut result=match settings.blend_mode{
  BlendMode::EraseAlpha=>{let mut r=color;r[3]=(color[3]-paint[3]).max(0.0);r}
  BlendMode::AddAlpha=>{let mut r=blend_mix(color,paint);r[3]=(color[3]+paint[3]).min(1.0);r}
  _=>blend_mix(color,paint)};
 if settings.lock_alpha{result[3]=color[3];}
 result}
/// Debug color: odd 8-row bands halved (DEBUG_PIXEL_NODES upstream).
pub fn paint_debug_color(mut scene:Vec4,img_y:i32)->Vec4{
 if(img_y>>3)&1!=0{scene[0]*=0.5;scene[1]*=0.5;scene[2]*=0.5;}scene}
pub fn calc_pixel_row_positions(start:Vec3,delta:Vec3,count:usize)->Vec<Vec3>{
 (0..count).map(|i|add(start,scale(delta,i as f32))).collect()}
/// Stencil mask factor; zero tri factor stays zero.
pub fn stencil_factor(mask_alpha:f32,inverted:bool)->f32{
 if inverted{1.0-mask_alpha}else{mask_alpha}}
pub fn apply_automask_factors(factors:&mut[f32],tri_factor:f32){
 for f in factors{*f*=tri_factor;}}
/// Non-zero span iterator core: (start,end) runs of nonzero factors.
pub fn nonzero_spans(factors:&[f32])->Vec<(usize,usize)>{
 let mut out=Vec::new();let mut i=0;
 while i<factors.len(){if factors[i]==0.0{i+=1;continue;}
  let start=i;while i<factors.len()&&factors[i]!=0.0{i+=1;}
  out.push((start,i));}
 out}
pub fn collect_dirty_tiles(node_dirty:&[Vec<i32>],node_mask:&[usize])->Vec<i32>{
 let mut out=Vec::new();
 for&n in node_mask{for t in &node_dirty[n]{if !out.contains(t){out.push(*t);}}}
 out}
pub fn distance_sq_to_bounds(p:Vec3,mn:Vec3,mx:Vec3)->f32{
 (0..3).map(|i|{let d=if p[i]<mn[i]{mn[i]-p[i]}else if p[i]>mx[i]{p[i]-mx[i]}else{0.0};d*d}).sum()}
/// Brush color: invert toggle picks secondary; alpha always 1 pre-blend.
pub fn brush_paint_color(primary:[f32;3],secondary:[f32;3],invert:bool)->Vec4{
 let c=if invert{secondary}else{primary};[c[0],c[1],c[2],1.0]}
pub fn mask_brush_color(weight:f32,inverted:bool)->Vec4{
 let v=if inverted{1.0-weight}else{weight};[v,v,v,1.0]}
/// Paint pixels: constant color or per-pixel source colors, factor-gated.
pub fn do_paint_pixels(pixels:&mut[Vec4],factors:&[f32],colors:&[Vec4],
 settings:&PaintBlendSettings){
 for i in 0..pixels.len(){if factors[i]==0.0{continue;}
  pixels[i]=paint_blend_pixel(colors[i],settings,factors[i],pixels[i]);}}
pub fn do_3d_image_paint_brush(pixels:&mut[Vec4],factors:&[f32],
 primary:[f32;3],secondary:[f32;3],invert:bool,
 source_colors:Option<&[Vec4]>,settings:&PaintBlendSettings){
 let color=brush_paint_color(primary,secondary,invert);
 match source_colors{Some(src)=>do_paint_pixels(pixels,factors,src,settings),
  None=>{let colors=vec![color;pixels.len()];
   do_paint_pixels(pixels,factors,&colors,settings);}}}
pub fn do_3d_image_mask_brush(pixels:&mut[Vec4],factors:&[f32],weight:f32,
 inverted:bool,settings:&PaintBlendSettings){
 let colors=vec![mask_brush_color(weight,inverted);pixels.len()];
 do_paint_pixels(pixels,factors,&colors,settings);}
/// Smear: sample position offset by -delta (anchored: grab delta, else
/// location-last); bounds center/radius grow by |delta|. First step of
/// a symmetry pass returns None.
pub fn smear_delta(first_step:bool,anchored:bool,grab_delta:Vec3,
 location:Vec3,last_location:Vec3)->Option<Vec3>{
 if first_step{return None;}
 Some(scale(if anchored{grab_delta}else{sub(location,last_location)},-1.0))}
pub fn smear_bounds(location:Vec3,radius:f32,brush_delta:Vec3,view_normal:Vec3,
 shape:FalloffShape)->BrushBounds{
 BrushBounds::new(shape,add(location,brush_delta),radius+length(brush_delta),view_normal)}
/// Nearest-color lookup stand-in (KD-tree upstream): nearest sample with
/// nonzero factor.
pub fn find_nearest_color(positions:&[Vec3],factors:&[f32],colors:&[Vec4],
 query:Vec3)->Option<Vec4>{
 let mut best:Option<(f32,Vec4)>=None;
 for i in 0..positions.len(){if factors[i]==0.0{continue;}
  let d=sub(positions[i],query);let dsq=dot(d,d);
  if best.map(|(b,_)|dsq<b).unwrap_or(true){best=Some((dsq,colors[i]));}}
 best.map(|(_,c)|c)}
#[cfg(test)]mod tests{use super::*;
 #[test]fn sphere_bounds(){let b=BrushBounds::new(FalloffShape::Sphere,[0.0;3],1.0,[0.0,0.0,1.0]);
  assert!(b.intersects_triangle([0.5,0.0,0.0],[0.6,0.0,0.0],[0.5,0.1,0.0]));
  assert!(!b.intersects_triangle([5.0,0.0,0.0],[6.0,0.0,0.0],[5.0,1.0,0.0]));}
 #[test]fn tube_bounds(){let b=BrushBounds::new(FalloffShape::Tube,[0.0;3],1.0,[0.0,0.0,1.0]);
  assert!(b.intersects_triangle([0.0,0.0,100.0],[0.1,0.0,100.0],[0.0,0.1,100.0]));}
 #[test]fn lock_alpha_exclusions(){
  assert!(!PaintBlendSettings::new(1.0,BlendMode::EraseAlpha,true).lock_alpha);
  assert!(PaintBlendSettings::new(1.0,BlendMode::Mix,true).lock_alpha);}
 #[test]fn mask_color(){assert_eq!(mask_brush_color(0.25,true),[0.75,0.75,0.75,1.0]);}
 #[test]fn spans_and_dirty(){assert_eq!(nonzero_spans(&[0.0,1.0,1.0,0.0,2.0]),vec![(1,3),(4,5)]);
  assert_eq!(collect_dirty_tiles(&[vec![1,2],vec![2,3]],&[0,1]),vec![1,2,3]);}
 #[test]fn smear_first_step(){assert!(smear_delta(true,false,[0.0;3],[1.0,0.0,0.0],[0.0;3]).is_none());
  assert_eq!(smear_delta(false,false,[0.0;3],[1.0,0.0,0.0],[0.0;3]),Some([-1.0,0.0,0.0]));}}
