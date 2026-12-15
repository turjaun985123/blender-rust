//! Rust conversion of upstream Blender file `source/blender/geometry/intern/uv_pack.cc` (write-only batch GEO1).
//! Self-contained: local stand-in types replace BKE/DNA/BLI dependencies.

pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/uv_pack.cc";
pub const ORIGINAL_LINES: u32 = 2492;
pub const STATUS: &str = "written-partial: optimal square-in-square packing tables omitted; box-pack uses skyline stand-in for BLI_box_pack_2d";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec2{pub x:f32,pub y:f32}
impl Vec2{
 pub const ZERO:Self=Self{x:0.0,y:0.0};
 pub fn new(x:f32,y:f32)->Self{Self{x,y}}
 pub fn splat(v:f32)->Self{Self::new(v,v)}
 pub fn length_squared(self)->f32{self.x*self.x+self.y*self.y}
}
impl std::ops::Add for Vec2{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y)}}
impl std::ops::Sub for Vec2{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y)}}
impl std::ops::Neg for Vec2{type Output=Self;fn neg(self)->Self{Self::new(-self.x,-self.y)}}
impl std::ops::Mul<f32> for Vec2{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s)}}
impl std::ops::AddAssign for Vec2{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec2{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Rect{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
impl Rect{
 pub fn size_x(&self)->f32{self.xmax-self.xmin}
 pub fn size_y(&self)->f32{self.ymax-self.ymin}
 fn do_minmax(&mut self,p:Vec2){self.xmin=self.xmin.min(p.x);self.xmax=self.xmax.max(p.x);
  self.ymin=self.ymin.min(p.y);self.ymax=self.ymax.max(p.y);}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]
pub enum MarginMethod{Scaled=0,Add=1,Fraction=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]
pub enum RotationMethod{None=0,AxisAligned=1,AxisAlignedX=2,AxisAlignedY=3,Cardinal=4,Any=5}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]
pub enum ShapeMethod{Aabb=0,Convex=1,Concave=2}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]#[repr(i32)]
pub enum PinMethod{None=0,Ignore=1,LockRotation=2,LockRotationScale=3,LockScale=4,LockAll=5}

#[derive(Clone,Debug)]
pub struct UVPackIslandParams{
 pub rotate_method:RotationMethod,pub scale_to_fit:bool,pub only_selected_uvs:bool,
 pub only_selected_faces:bool,pub use_seams:bool,pub correct_aspect:bool,
 pub pin_method:PinMethod,pub pin_unselected:bool,pub merge_overlap:bool,
 pub margin:f32,pub margin_method:MarginMethod,pub udim_base_offset:[f32;2],
 pub target_extent:f32,pub target_aspect_y:f32,pub shape_method:ShapeMethod,
 pub cancelled:bool,pub progress:Option<f32>,
}
impl Default for UVPackIslandParams{
 fn default()->Self{Self{rotate_method:RotationMethod::None,scale_to_fit:true,
  only_selected_uvs:false,only_selected_faces:false,use_seams:false,correct_aspect:false,
  pin_method:PinMethod::None,pin_unselected:false,merge_overlap:false,margin:0.001,
  margin_method:MarginMethod::Scaled,udim_base_offset:[0.0,0.0],target_extent:1.0,
  target_aspect_y:1.0,shape_method:ShapeMethod::Aabb,cancelled:false,progress:None}}
}
impl UVPackIslandParams{pub fn is_cancelled(&self)->bool{self.cancelled}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct UVPhi{pub translation:Vec2,pub rotation:f32}
impl Default for UVPhi{fn default()->Self{Self{translation:Vec2::new(-1.0,-1.0),rotation:0.0}}}
impl UVPhi{pub fn is_valid(&self)->bool{self.translation.x!=-1.0}}

/// Compute `mat * (a + b)` in double precision to limit UV round-off.
pub fn mul_v2_m2_add_v2v2(mat:&[[f32;2];2],a:[f32;2],b:[f32;2])->[f32;2]{
 let x=a[0] as f64+b[0] as f64;let y=a[1] as f64+b[1] as f64;
 [(mat[0][0] as f64*x+mat[1][0] as f64*y) as f32,
  (mat[0][1] as f64*x+mat[1][1] as f64*y) as f32]}
fn apply_mat(mat:&[[f32;2];2],v:Vec2)->Vec2{
 Vec2::new(mat[0][0]*v.x+mat[1][0]*v.y,mat[0][1]*v.x+mat[1][1]*v.y)}

fn dist_signed_squared_to_edge(probe:Vec2,uva:Vec2,uvb:Vec2)->f32{
 let edge=uvb-uva;let side=probe-uva;
 let edge_len_sq=edge.length_squared();
 if edge_len_sq<1e-40{return side.length_squared();}
 let numerator=edge.x*side.y-edge.y*side.x;
 let ssq=if numerator>=0.0{numerator*numerator}else{-numerator*numerator};
 ssq/edge_len_sq}
fn get_aspect_scaled_extent(e:&Rect,p:&UVPackIslandParams)->f32{
 (e.size_x()/p.target_aspect_y).max(e.size_y())}
fn get_aspect_scaled_area(e:&Rect,p:&UVPackIslandParams)->f32{
 (e.size_x()/p.target_aspect_y)*e.size_y()}
/// True when `b` is a preferred layout over `a`.
fn is_larger(a:&Rect,b:&Rect,p:&UVPackIslandParams)->bool{
 let(ea,eb)=(get_aspect_scaled_extent(a,p),get_aspect_scaled_extent(b,p));
 if (ea-eb).abs()<=f32::EPSILON*64.0*ea.abs().max(eb.abs()).max(1.0){
  return get_aspect_scaled_area(b,p)<get_aspect_scaled_area(a,p);}
 eb<ea}
fn sincos_rotate_90(s:Vec2)->Vec2{Vec2::new(s.y,-s.x)}
fn sincos_wrap(s:Vec2)->Vec2{if s.y<=0.0{-s}else{s}}
fn sincos_plusminus_90(s:Vec2)->Vec2{
 let mut r=sincos_wrap(s);let eps=0.1f32.to_radians();
 if r.x.abs()<eps{r=Vec2::new(0.0,1.0);}
 else if r.y.abs()<eps{r=Vec2::new(if r.x<0.0{-1.0}else{1.0},0.0);}
 r}
fn transformation_from_sincos(s:Vec2,aspect_y:f32)->[[f32;2];2]{
 [[s.y,-s.x*aspect_y],[s.x/aspect_y,s.y]]}
fn inverse_transformation_from_sincos(s:Vec2,aspect_y:f32)->[[f32;2];2]{
 [[s.y,s.x*aspect_y],[-s.x/aspect_y,s.y]]}

/// Monotone-chain convex hull, counter-clockwise.
pub fn convex_hull_2d(points:&[Vec2])->Vec<Vec2>{
 let mut pts:Vec<Vec2>=points.to_vec();
 pts.sort_by(|a,b|a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal)
  .then(a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal)));
 pts.dedup_by(|a,b|a.x==b.x&&a.y==b.y);
 if pts.len()<=1{return pts;}
 let cross=|o:Vec2,a:Vec2,b:Vec2|(a.x-o.x)*(b.y-o.y)-(a.y-o.y)*(b.x-o.x);
 let mut lower:Vec<Vec2>=Vec::new();
 for &p in &pts{while lower.len()>=2&&cross(lower[lower.len()-2],lower[lower.len()-1],p)<=0.0{lower.pop();}lower.push(p);}
 let mut upper:Vec<Vec2>=Vec::new();
 for &p in pts.iter().rev(){while upper.len()>=2&&cross(upper[upper.len()-2],upper[upper.len()-1],p)<=0.0{upper.pop();}upper.push(p);}
 lower.pop();upper.pop();lower.extend(upper);lower}

/// Ear-clipping triangulation of a simple polygon.
pub fn polyfill_calc(uvs:&[Vec2])->Vec<[usize;3]>{
 let n=uvs.len();if n<3{return Vec::new();}
 let area2:f32=(0..n).map(|i|{let a=uvs[i];let b=uvs[(i+1)%n];a.x*b.y-b.x*a.y}).sum();
 let mut idx:Vec<usize>=(0..n).collect();if area2<0.0{idx.reverse();}
 let cross=|a:Vec2,b:Vec2,c:Vec2|(b.x-a.x)*(c.y-a.y)-(b.y-a.y)*(c.x-a.x);
 let in_tri=|p:Vec2,a:Vec2,b:Vec2,c:Vec2|cross(a,b,p)>=0.0&&cross(b,c,p)>=0.0&&cross(c,a,p)>=0.0;
 let mut tris=Vec::new();let mut guard=0;
 while idx.len()>3&&guard<n*n+16{
  guard+=1;let m=idx.len();let mut clipped=false;
  for i in 0..m{
   let(ia,ib,ic)=(idx[(i+m-1)%m],idx[i],idx[(i+1)%m]);
   let(a,b,c)=(uvs[ia],uvs[ib],uvs[ic]);
   if cross(a,b,c)<=0.0{continue;}
   if idx.iter().any(|&j|j!=ia&&j!=ib&&j!=ic&&in_tri(uvs[j],a,b,c)){continue;}
   tris.push([ia,ib,ic]);idx.remove(i);clipped=true;break;}
  if !clipped{break;}}
 if idx.len()==3{tris.push([idx[0],idx[1],idx[2]]);}
 else if idx.len()>3{for i in 1..idx.len()-1{tris.push([idx[0],idx[i],idx[i+1]]);}}
 tris}

#[derive(Clone,Debug)]
pub struct PackIsland{
 pub aspect_y:f32,pub pinned:bool,pub pre_translate:Vec2,pub angle:f32,pub caller_index:i32,
 pub pivot:Vec2,pub half_diagonal:Vec2,pub pre_rotate_sincos:Vec2,pub triangle_vertices:Vec<Vec2>,
}
impl Default for PackIsland{
 fn default()->Self{Self{aspect_y:1.0,pinned:false,pre_translate:Vec2::ZERO,angle:0.0,
  caller_index:-31415927,pivot:Vec2::ZERO,half_diagonal:Vec2::ZERO,
  pre_rotate_sincos:Vec2::new(0.0,1.0),triangle_vertices:Vec::new()}}
}
impl PackIsland{
 pub fn new()->Self{Self::default()}
 pub fn add_triangle(&mut self,uv0:Vec2,uv1:Vec2,uv2:Vec2){
  if dist_signed_squared_to_edge(uv0,uv1,uv2)<0.0{self.triangle_vertices.extend([uv0,uv1,uv2]);}
  else{self.triangle_vertices.extend([uv0,uv2,uv1]);}}
 pub fn add_polygon(&mut self,uvs:&[Vec2]){
  assert!(uvs.len()>=3);
  if uvs.len()==3{self.add_triangle(uvs[0],uvs[1],uvs[2]);return;}
  for tri in polyfill_calc(uvs){self.add_triangle(uvs[tri[0]],uvs[tri[1]],uvs[tri[2]]);}}
 fn calculate_pivot(&mut self){
  if self.triangle_vertices.is_empty(){self.pivot=Vec2::ZERO;self.half_diagonal=Vec2::ZERO;return;}
  let mut min=self.triangle_vertices[0];let mut max=min;
  for &p in &self.triangle_vertices{
   min.x=min.x.min(p.x);min.y=min.y.min(p.y);max.x=max.x.max(p.x);max.y=max.y.max(p.y);}
  self.pivot=(min+max)*0.5;self.half_diagonal=(max-min)*0.5;}
 fn calculate_pre_rotation(&mut self,params:&UVPackIslandParams){
  self.pre_rotate_sincos=Vec2::new(0.0,1.0);
  if params.rotate_method==RotationMethod::Cardinal{return;}
  if !self.can_rotate_before_pack(params){return;}
  let coords:Vec<Vec2>=self.triangle_vertices.iter()
   .map(|p|Vec2::new(p.x*self.aspect_y,p.y)).collect();
  let hull=convex_hull_2d(&coords);
  if hull.len()<2{return;}
  let mut best_area=f32::INFINITY;let mut fit_sincos=Vec2::new(0.0,1.0);
  for i in 0..hull.len(){
   let edge=hull[(i+1)%hull.len()]-hull[i];
   let len=edge.length_squared().sqrt();if len<=0.0{continue;}
   let dir=edge*(1.0/len);
   let mut min=Vec2::splat(f32::INFINITY);let mut max=Vec2::splat(f32::NEG_INFINITY);
   for &p in &coords{
    let q=Vec2::new(p.x*dir.x+p.y*dir.y,-p.x*dir.y+p.y*dir.x);
    min.x=min.x.min(q.x);min.y=min.y.min(q.y);max.x=max.x.max(q.x);max.y=max.y.max(q.y);}
   let area=(max.x-min.x)*(max.y-min.y);
   if area<best_area{best_area=area;fit_sincos=Vec2::new(dir.y,dir.x);}}
  let mut sincos=Vec2::new(-fit_sincos.x,fit_sincos.y);
  let matrix=[[fit_sincos.y,fit_sincos.x],[-fit_sincos.x,fit_sincos.y]];
  let mut min=Vec2::splat(f32::INFINITY);let mut max=Vec2::splat(f32::NEG_INFINITY);
  for &p in &coords{let q=apply_mat(&matrix,p);
   min.x=min.x.min(q.x);min.y=min.y.min(q.y);max.x=max.x.max(q.x);max.y=max.y.max(q.y);}
  let diagonal=max-min;
  match params.rotate_method{
   RotationMethod::AxisAlignedX=>{
    if diagonal.x<diagonal.y{sincos=sincos_rotate_90(sincos);}sincos=sincos_wrap(sincos);}
   RotationMethod::AxisAlignedY=>{
    if diagonal.x>diagonal.y{sincos=sincos_rotate_90(sincos);}sincos=sincos_wrap(sincos);}
   _=>{if diagonal.y<diagonal.x{sincos=sincos_rotate_90(sincos);}sincos=sincos_plusminus_90(sincos);}}
  if sincos==Vec2::new(0.0,1.0){return;}
  self.pre_rotate_sincos=sincos;
  let mat=transformation_from_sincos(sincos,self.aspect_y);
  for p in &mut self.triangle_vertices{*p=apply_mat(&mat,*p);}}
 pub fn finalize_geometry(&mut self,params:&UVPackIslandParams){
  assert!(self.triangle_vertices.len()>=3);
  self.calculate_pre_rotation(params);
  if params.shape_method==ShapeMethod::Convex&&self.triangle_vertices.len()>3{
   let hull=convex_hull_2d(&self.triangle_vertices);
   if hull.len()>=3{self.triangle_vertices.clear();self.add_polygon(&hull);}}
  self.calculate_pivot();}
 pub fn place(&mut self,scale:f32,phi:UVPhi){
  self.angle=phi.rotation+self.pre_rotate_sincos.x.atan2(self.pre_rotate_sincos.y);
  let inv=self.build_inverse_transformation(scale,phi.rotation as f64);
  self.pre_translate=apply_mat(&inv,phi.translation)-self.pivot;
  if self.pre_rotate_sincos!=Vec2::new(0.0,1.0){
   let inv2=inverse_transformation_from_sincos(self.pre_rotate_sincos,self.aspect_y);
   self.pre_translate=apply_mat(&inv2,self.pre_translate);}}
 pub fn build_transformation(&self,scale:f32,angle:f64)->[[f32;2];2]{
  let(sin,cos)=(angle.sin() as f32,angle.cos() as f32);
  [[cos*scale,-sin*scale*self.aspect_y],[sin*scale/self.aspect_y,cos*scale]]}
 pub fn build_inverse_transformation(&self,scale:f32,angle:f64)->[[f32;2];2]{
  let(sin,cos)=(angle.sin() as f32,angle.cos() as f32);
  [[cos/scale,sin/scale*self.aspect_y],[-sin/scale/self.aspect_y,cos/scale]]}
 pub fn get_diagonal_support(&self,scale:f32,rotation:f32,margin:f32)->Vec2{
  let deg=|d:f32|d.to_radians();
  if rotation==deg(-180.0)||rotation==0.0||rotation==deg(180.0){
   return self.half_diagonal*scale+Vec2::splat(margin);}
  if rotation==deg(-90.0)||rotation==deg(90.0)||rotation==deg(270.0){
   return Vec2::new(self.half_diagonal.y/self.aspect_y,self.half_diagonal.x*self.aspect_y)*scale
    +Vec2::splat(margin);}
  let matrix=self.build_transformation(scale,rotation as f64);
  let rotated=apply_mat(&matrix,self.half_diagonal);
  let(sx,sy)=(rotated.x.abs(),rotated.y.abs());
  Vec2::new(sx+sy*0.7071+margin,sx*0.7071+sy+margin)}
 pub fn get_diagonal_support_d4(&self,scale:f32,rotation:f32,margin:f32)->Vec2{
  let snapped=(rotation/std::f32::consts::FRAC_PI_2).round()*std::f32::consts::FRAC_PI_2;
  self.get_diagonal_support(scale,snapped,margin)}
 pub fn can_rotate_before_pack(&self,params:&UVPackIslandParams)->bool{
  let method=match params.rotate_method{
   RotationMethod::AxisAlignedX|RotationMethod::AxisAlignedY=>RotationMethod::AxisAligned,
   other=>other};
  can_rotate_with_method(self,params,method)}
 pub fn can_rotate(&self,params:&UVPackIslandParams)->bool{
  can_rotate_with_method(self,params,params.rotate_method)}
 pub fn can_scale(&self,params:&UVPackIslandParams)->bool{
  if !params.scale_to_fit{return false;}
  if !self.pinned{return true;}
  !matches!(params.pin_method,PinMethod::LockAll|PinMethod::LockScale|PinMethod::LockRotationScale)}
 pub fn can_translate(&self,params:&UVPackIslandParams)->bool{
  !self.pinned||params.pin_method!=PinMethod::LockAll}
}
fn can_rotate_with_method(island:&PackIsland,params:&UVPackIslandParams,method:RotationMethod)->bool{
 if matches!(method,RotationMethod::None|RotationMethod::AxisAlignedX|RotationMethod::AxisAlignedY){
  return false;}
 if !island.pinned{return true;}
 !matches!(params.pin_method,PinMethod::LockAll|PinMethod::LockRotation|PinMethod::LockRotationScale)}
fn can_rotate_all(islands:&[PackIsland],params:&UVPackIslandParams)->bool{
 islands.iter().all(|i|i.can_rotate(params))}

#[derive(Clone,Copy,Debug)]
struct UVAABBIsland{uv_diagonal:Vec2,index:usize,aspect_y:f32}

/// "Alpaca" L-shaped strip packer without rotation, O(n) after sorting.
fn pack_islands_alpaca_turbo(exclude_index:usize,exclude:&Rect,islands:&[UVAABBIsland],
 target_aspect_y:f32,phis:&mut[UVPhi])->Rect{
 let mut next_u1=exclude.xmax;let mut next_v1=exclude.ymax;
 let mut zigzag=next_u1<next_v1*target_aspect_y;
 let mut u0=if zigzag{next_u1}else{0.0};
 let mut v0=if zigzag{0.0}else{next_v1};
 for island in &islands[exclude_index.min(islands.len())..]{
  let(dsm_u,dsm_v)=(island.uv_diagonal.x,island.uv_diagonal.y);
  let restart=if zigzag{next_v1<v0+dsm_v}else{next_u1<u0+dsm_u};
  if restart{
   zigzag=next_u1<next_v1*target_aspect_y;
   u0=if zigzag{next_u1}else{0.0};v0=if zigzag{0.0}else{next_v1};}
  let phi=&mut phis[island.index];
  phi.rotation=0.0;
  phi.translation=Vec2::new(u0+dsm_u*0.5,v0+dsm_v*0.5);
  if zigzag{v0+=dsm_v;next_u1=next_u1.max(u0+dsm_u);next_v1=next_v1.max(v0);}
  else{u0+=dsm_u;next_v1=next_v1.max(v0+dsm_v);next_u1=next_u1.max(u0);}}
 Rect{xmin:0.0,xmax:next_u1,ymin:0.0,ymax:next_v1}}

fn update_hole_rotate(hole:&mut Vec2,hole_diagonal:&mut Vec2,hole_rotate:&mut bool,
 u0:f32,v0:f32,u1:f32,v1:f32){
 debug_assert!(hole_diagonal.x<=hole_diagonal.y);
 let hole_area=hole_diagonal.x*hole_diagonal.y;
 let quad_area=(u1-u0)*(v1-v0);
 if quad_area<=hole_area{return;}
 *hole=Vec2::new(u0,v0);
 *hole_diagonal=Vec2::new(u1-u0,v1-v0);
 if hole_diagonal.y<hole_diagonal.x{
  std::mem::swap(&mut hole_diagonal.x,&mut hole_diagonal.y);*hole_rotate=true;}
 else{*hole_rotate=false;}}

/// Alpaca packer with 90-degree rotation and a tracked free "hole".
fn pack_islands_alpaca_rotate(exclude_index:usize,exclude:&Rect,islands:&[UVAABBIsland],
 target_aspect_y:f32,phis:&mut[UVPhi])->Rect{
 let mut next_u1=exclude.xmax;let mut next_v1=exclude.ymax;
 let mut zigzag=next_u1/target_aspect_y<next_v1;
 let mut hole=Vec2::ZERO;let mut hole_diagonal=Vec2::ZERO;let mut hole_rotate=false;
 let mut u0=if zigzag{next_u1}else{0.0};
 let mut v0=if zigzag{0.0}else{next_v1};
 for island in &islands[exclude_index.min(islands.len())..]{
  let uvdiag_x=island.uv_diagonal.x*island.aspect_y;
  let min_dsm=uvdiag_x.min(island.uv_diagonal.y);
  let max_dsm=uvdiag_x.max(island.uv_diagonal.y);
  if min_dsm<hole_diagonal.x&&max_dsm<hole_diagonal.y{
   let phi=&mut phis[island.index];
   if hole_rotate==(min_dsm==island.uv_diagonal.x){
    phi.rotation=90.0f32.to_radians();
    phi.translation=Vec2::new(hole.x+island.uv_diagonal.y*0.5/island.aspect_y,
     hole.y+island.uv_diagonal.x*0.5*island.aspect_y);}
   else{
    phi.rotation=0.0;
    phi.translation=Vec2::new(hole.x+island.uv_diagonal.x*0.5,
     hole.y+island.uv_diagonal.y*0.5);}
   let p=[hole.x,hole.y,
    hole.x+(if hole_rotate{max_dsm}else{min_dsm})/island.aspect_y,
    hole.y+(if hole_rotate{min_dsm}else{max_dsm}),
    hole.x+(if hole_rotate{hole_diagonal.y}else{hole_diagonal.x}),
    hole.y+(if hole_rotate{hole_diagonal.x}else{hole_diagonal.y})];
   hole_diagonal.x=0.0;
   update_hole_rotate(&mut hole,&mut hole_diagonal,&mut hole_rotate,p[0],p[3],p[4],p[5]);
   update_hole_rotate(&mut hole,&mut hole_diagonal,&mut hole_rotate,p[2],p[1],p[4],p[5]);
   continue;}
  let restart=if zigzag{next_v1<v0+min_dsm}else{next_u1<u0+min_dsm/island.aspect_y};
  if restart{
   update_hole_rotate(&mut hole,&mut hole_diagonal,&mut hole_rotate,u0,v0,next_u1,next_v1);
   zigzag=next_u1/target_aspect_y<next_v1;
   u0=if zigzag{next_u1}else{0.0};v0=if zigzag{0.0}else{next_v1};}
  let phi=&mut phis[island.index];
  if zigzag==(min_dsm==uvdiag_x){
   phi.rotation=90.0f32.to_radians();
   phi.translation=Vec2::new(u0+island.uv_diagonal.y*0.5/island.aspect_y,
    v0+island.uv_diagonal.x*0.5*island.aspect_y);}
  else{
   phi.rotation=0.0;
   phi.translation=Vec2::new(u0+island.uv_diagonal.x*0.5,v0+island.uv_diagonal.y*0.5);}
  if zigzag{v0+=min_dsm;next_u1=next_u1.max(u0+max_dsm/island.aspect_y);next_v1=next_v1.max(v0);}
  else{u0+=min_dsm/island.aspect_y;next_v1=next_v1.max(v0+max_dsm);next_u1=next_u1.max(u0);}}
 Rect{xmin:0.0,xmax:next_u1,ymin:0.0,ymax:next_v1}}

fn pack_islands_fast(exclude_index:usize,exclude:&Rect,aabbs:&[UVAABBIsland],rotate:bool,
 target_aspect_y:f32,phis:&mut[UVPhi])->Rect{
 if rotate{pack_islands_alpaca_rotate(exclude_index,exclude,aabbs,target_aspect_y,phis)}
 else{pack_islands_alpaca_turbo(exclude_index,exclude,aabbs,target_aspect_y,phis)}}

/// Goebel's square-in-square construction for equal squares.
fn pack_gobel(aabbs:&[UVAABBIsland],scale:f32,m:i32,phis:&mut[UVPhi]){
 for(i,aabb)in aabbs.iter().enumerate(){
  let i=i as i32;let phi=&mut phis[aabb.index];
  phi.rotation=0.0;
  if i==0{phi.translation=Vec2::splat(0.5*scale);continue;}
  let xx=(i-1)%m;let yy=(i-1)/m;
  phi.translation=Vec2::new((xx as f32+0.5)*scale,(yy as f32+0.5)*scale);
  if xx>=yy{phi.translation.x+=(1.0+0.5f32.sqrt())*scale;}
  else{phi.translation.y+=0.5f32.sqrt()*scale;}
  if i==m*(m+1)+1{
   phi.translation.x+=(m as f32+0.5f32.sqrt())*scale;phi.translation.y-=scale;}
  else if i>m*(m+1)+1{
   phi.rotation=45.0f32.to_radians();
   phi.translation.x=((i-m*(m+1)) as f32-1.5)*phi.rotation.cos()*scale+scale;
   phi.translation.y=phi.translation.x;}}}

/// Goebel-family attempt for counts of the form a*a+a+3+floor((a-1)*sqrt(2)).
fn pack_islands_optimal_pack(aabbs:&[UVAABBIsland],params:&UVPackIslandParams,
 phis:&mut[UVPhi],extent:&mut Rect){
 if params.shape_method==ShapeMethod::Aabb{return;}
 if params.target_aspect_y!=1.0{return;}
 if params.rotate_method!=RotationMethod::Any{return;}
 let large_uv=aabbs.iter().fold(0.0f32,|m,a|m.max(a.uv_diagonal.x).max(a.uv_diagonal.y));
 let mut count=aabbs.len() as i32;
 // Counts with known better constructions are padded to the next known one.
 match count{37=>count=38,50|51=>count=52,65|66=>count=67,_=>{}}
 for a in 1..20{
  let n=a*a+a+3+((a-1) as f32*2.0f32.sqrt()).floor() as i32;
  if count==n{
   let max_uv=large_uv*(a as f32+1.0+0.5f32.sqrt());
   let candidate=Rect{xmin:0.0,xmax:max_uv,ymin:0.0,ymax:max_uv};
   if is_larger(extent,&candidate,params){
    *extent=candidate;pack_gobel(aabbs,large_uv,a,phis);}
   return;}}}

/// Skyline bottom-left box packer (stand-in for BLI_box_pack_2d); never rotates.
fn pack_island_box_pack_2d(aabbs:&[UVAABBIsland],params:&UVPackIslandParams,
 phis:&mut[UVPhi],extent:&mut Rect){
 #[derive(Clone,Copy)]struct Placed{x:f32,y:f32,w:f32,h:f32}
 let mut placed:Vec<Placed>=Vec::new();
 let mut positions:Vec<(f32,f32)>=Vec::new();
 for aabb in aabbs{
  let w=aabb.uv_diagonal.x/params.target_aspect_y;
  let h=aabb.uv_diagonal.y;
  let mut candidates:Vec<f32>=vec![0.0];
  for p in &placed{candidates.push(p.x+p.w);}
  let mut best:Option<(f32,f32)>=None;
  for &cx in &candidates{
   let mut cy=0.0f32;
   for p in &placed{
    if cx<p.x+p.w&&p.x<cx+w{cy=cy.max(p.y+p.h);}}
   let better=match best{None=>true,Some((bx,by))=>cy<by||(cy==by&&cx<bx)};
   if better{best=Some((cx,cy));}}
  let(x,y)=best.unwrap_or((0.0,0.0));
  placed.push(Placed{x,y,w,h});positions.push((x,y));}
 let box_max_u=placed.iter().fold(0.0f32,|m,p|m.max(p.x+p.w))*params.target_aspect_y;
 let box_max_v=placed.iter().fold(0.0f32,|m,p|m.max(p.y+p.h));
 let candidate=Rect{xmin:0.0,xmax:box_max_u,ymin:0.0,ymax:box_max_v};
 if is_larger(extent,&candidate,params){
  *extent=candidate;
  for(aabb,(x,y))in aabbs.iter().zip(&positions){
   let phi=&mut phis[aabb.index];
   phi.rotation=0.0;
   phi.translation=Vec2::new((x+aabb.uv_diagonal.x/params.target_aspect_y*0.5)*params.target_aspect_y,
    y+aabb.uv_diagonal.y*0.5);}}}

/// Bitmap of signed distances used by the xatlas-style packer.
struct Occupancy{
 bitmap_radix:i32,bitmap_scale_reciprocal:f32,bitmap:Vec<f32>,
 witness:Vec2,witness_distance:f32,triangle_hint:usize,
}
const OCCUPANCY_TERMINAL:f32=1048576.0;
impl Occupancy{
 fn new(initial_scale:f32)->Self{
  let radix=800;
  let mut occ=Self{bitmap_radix:radix,bitmap_scale_reciprocal:1.0,
   bitmap:vec![OCCUPANCY_TERMINAL;(radix*radix) as usize],
   witness:Vec2::new(-1.0,-1.0),witness_distance:0.0,triangle_hint:0};
  occ.increase_scale();
  occ.bitmap_scale_reciprocal=radix as f32/initial_scale;
  occ}
 fn increase_scale(&mut self){
  debug_assert!(self.bitmap_scale_reciprocal>0.0);
  self.bitmap_scale_reciprocal*=0.5;self.clear();}
 fn clear(&mut self){
  for v in &mut self.bitmap{*v=OCCUPANCY_TERMINAL;}
  self.witness=Vec2::new(-1.0,-1.0);self.witness_distance=0.0;self.triangle_hint=0;}
 fn trace_triangle(&mut self,uv0:Vec2,uv1:Vec2,uv2:Vec2,margin:f32,write:bool)->f32{
  let x0=uv0.x.min(uv1.x).min(uv2.x);let y0=uv0.y.min(uv1.y).min(uv2.y);
  let x1=uv0.x.max(uv1.x).max(uv2.x);let y1=uv0.y.max(uv1.y).max(uv2.y);
  let spread=if write{margin*2.0}else{0.0};
  let ix0=((x0-spread)*self.bitmap_scale_reciprocal).floor() as i32;
  let iy0=((y0-spread)*self.bitmap_scale_reciprocal).floor() as i32;
  let ix0=ix0.max(0);let iy0=iy0.max(0);
  let ix1=(((x1+spread)*self.bitmap_scale_reciprocal+2.0).floor() as i32).min(self.bitmap_radix);
  let iy1=(((y1+spread)*self.bitmap_scale_reciprocal+2.0).floor() as i32).min(self.bitmap_radix);
  let s=self.bitmap_scale_reciprocal;
  let(uv0s,uv1s,uv2s)=(uv0*s,uv1*s,uv2*s);
  let epsilon=0.7071f32.max(2.0*margin*s);
  if !write{
   let(wx,wy)=(self.witness.x as i32,self.witness.y as i32);
   if ix0<=wx&&wx<ix1&&iy0<=wy&&wy<iy1{
    let distance=signed_distance_fat_triangle(self.witness,uv0s,uv1s,uv2s);
    let extent=epsilon-distance-self.witness_distance;
    if extent>-0.1{return extent.max(0.0);}}}
  for y in (iy0..iy1).rev(){
   for x in (ix0..ix1).rev(){
    let idx=(y*self.bitmap_radix+x) as usize;
    let hotspot=self.bitmap[idx];
    if !write&&hotspot>epsilon{continue;}
    let probe=Vec2::new(x as f32,y as f32);
    let distance=signed_distance_fat_triangle(probe,uv0s,uv1s,uv2s);
    if write{self.bitmap[idx]=distance.min(hotspot);continue;}
    let extent=epsilon-distance-hotspot;
    if extent>0.0{self.witness=probe;self.witness_distance=hotspot;return extent;}}}
  -1.0}
 fn trace_island(&mut self,island:&PackIsland,phi:UVPhi,scale:f32,margin:f32,write:bool)->f32{
  let support=island.get_diagonal_support(scale,phi.rotation,margin);
  if !write&&(phi.translation.x<support.x||phi.translation.y<support.y){
   return OCCUPANCY_TERMINAL;}
  let matrix=island.build_transformation(scale,phi.rotation as f64);
  let pivot_transformed=apply_mat(&matrix,island.pivot);
  let delta=phi.translation-pivot_transformed;
  let vert_count=island.triangle_vertices.len();
  if vert_count<3{return -1.0;}
  let mut i=0;
  while i<vert_count{
   let j=(i+self.triangle_hint)%vert_count;
   let uv0=apply_mat(&matrix,island.triangle_vertices[j])+delta;
   let uv1=apply_mat(&matrix,island.triangle_vertices[j+1])+delta;
   let uv2=apply_mat(&matrix,island.triangle_vertices[j+2])+delta;
   let extent=self.trace_triangle(uv0,uv1,uv2,margin,write);
   if !write&&extent>=0.0{self.triangle_hint=j;return extent;}
   i+=3;}
  -1.0}
}
fn signed_distance_fat_triangle(probe:Vec2,uv0:Vec2,uv1:Vec2,uv2:Vec2)->f32{
 let d01=dist_signed_squared_to_edge(probe,uv0,uv1);
 let d12=dist_signed_squared_to_edge(probe,uv1,uv2);
 let d20=dist_signed_squared_to_edge(probe,uv2,uv0);
 let mut result=d01.max(d12).max(d20);
 if result<0.0{return -(-result).sqrt();}
 result=result.min((probe-uv0).length_squared());
 result=result.min((probe-uv1).length_squared());
 result=result.min((probe-uv2).length_squared());
 result.sqrt()}

fn find_best_fit_for_island(island:&PackIsland,scan_line:i32,occupancy:&mut Occupancy,
 scale:f32,angle_90_multiple:i32,margin:f32,target_aspect_y:f32)->UVPhi{
 let bitmap_scale=1.0/occupancy.bitmap_scale_reciprocal;
 let sqrt_aspect=target_aspect_y.sqrt();
 let scan_line_x=(scan_line as f32*sqrt_aspect) as i32;
 let scan_line_y=(scan_line as f32/sqrt_aspect) as i32;
 let mut phi=UVPhi::default();
 phi.rotation=(angle_90_multiple*90) as f32;
 phi.rotation=phi.rotation.to_radians();
 let support=island.get_diagonal_support(scale,phi.rotation,0.0);
 let mut t=((2.0*support.x+margin)*occupancy.bitmap_scale_reciprocal).ceil() as i32;
 while t<scan_line_x{
  phi.translation=Vec2::new(t as f32*bitmap_scale,scan_line_y as f32*bitmap_scale)-support;
  let extent=occupancy.trace_island(island,phi,scale,margin,false);
  if extent<0.0{return phi;}
  t+=1.max(extent as i32);}
 let mut t=((2.0*support.y+margin)*occupancy.bitmap_scale_reciprocal).ceil() as i32;
 while t<=scan_line_y{
  phi.translation=Vec2::new(scan_line_x as f32*bitmap_scale,t as f32*bitmap_scale)-support;
  let extent=occupancy.trace_island(island,phi,scale,margin,false);
  if extent<0.0{return phi;}
  t+=1.max(extent as i32);}
 UVPhi::default()}

fn guess_initial_scale(islands:&[PackIsland],scale:f32,margin:f32)->f32{
 let mut sum=1e-40f32;
 for island in islands{
  sum+=island.half_diagonal.x*2.0*scale+2.0*margin;
  sum+=island.half_diagonal.y*2.0*scale+2.0*margin;}
 sum.sqrt()/6.0}

struct UVMinimumEnclosingSquareFinder{
 scale:f32,margin:f32,best_quad:f32,best_angle:f32,best_bounds:Rect,points:Vec<Vec2>,
}
impl UVMinimumEnclosingSquareFinder{
 fn update(&mut self,angle:f64,params:&UVPackIslandParams)->f32{
  let dir=Vec2::new(angle.cos() as f32,angle.sin() as f32);
  let mut bounds=Rect{xmin:f32::INFINITY,xmax:f32::NEG_INFINITY,
   ymin:f32::INFINITY,ymax:f32::NEG_INFINITY};
  for &p in &self.points{
   bounds.do_minmax(Vec2::new(p.x*dir.x+p.y*dir.y,-p.x*dir.y+p.y*dir.x));}
  bounds.xmin-=self.margin;bounds.ymin-=self.margin;
  bounds.xmax+=self.margin;bounds.ymax+=self.margin;
  let current=get_aspect_scaled_extent(&bounds,params);
  if self.best_quad>current{
   self.best_quad=current;self.best_angle=angle as f32;self.best_bounds=bounds;}
  current}
 fn update_recursive(&mut self,angle0:f32,quad0:f32,angle1:f32,quad1:f32,
  params:&UVPackIslandParams){
  let angle_mid=(angle0+angle1)*0.5;
  let quad_mid=self.update(angle_mid as f64,params);
  let separation=angle1-angle0;
  if separation<0.002f32.to_radians(){return;}
  let search_mode=10.0f32.to_radians()<separation;
  if search_mode||quad0<=quad1{
   self.update_recursive(angle0,quad0,angle_mid,quad_mid,params);}
  if search_mode||quad1<=quad0{
   self.update_recursive(angle_mid,quad_mid,angle1,quad1,params);}}
}

fn rotate_inside_square(island_indices:&[UVAABBIsland],islands:&[PackIsland],
 params:&UVPackIslandParams,scale:f32,margin:f32,phis:&mut[UVPhi],extent:&mut Rect)->bool{
 if island_indices.is_empty(){return false;}
 if params.rotate_method!=RotationMethod::Any{return false;}
 if params.shape_method==ShapeMethod::Aabb&&island_indices.len()>1{return false;}
 let mut finder=UVMinimumEnclosingSquareFinder{scale,margin,
  best_quad:get_aspect_scaled_extent(extent,params)*0.999,best_angle:0.0,
  best_bounds:*extent,points:Vec::new()};
 for aabb in island_indices{
  let island=&islands[aabb.index];
  if island.aspect_y!=1.0{return false;}
  let island_scale=if island.can_scale(params){scale}else{1.0};
  let matrix=island.build_transformation(island_scale,phis[aabb.index].rotation as f64);
  let delta=phis[aabb.index].translation-apply_mat(&matrix,island.pivot);
  for &p in &island.triangle_vertices{
   finder.points.push(apply_mat(&matrix,p)+delta);}}
 finder.points=convex_hull_2d(&finder.points);
 let quad_180=finder.update((-180.0f32).to_radians() as f64,params);
 finder.update_recursive((-180.0f32).to_radians(),quad_180,
  180.0f32.to_radians(),quad_180,params);
 if finder.best_angle==0.0{return false;}
 for aabb in island_indices{
  let island=&islands[aabb.index];
  let matrix=island.build_transformation(1.0,finder.best_angle as f64);
  phis[aabb.index].rotation+=finder.best_angle;
  phis[aabb.index].translation=apply_mat(&matrix,phis[aabb.index].translation);
  phis[aabb.index].translation.x-=finder.best_bounds.xmin;
  phis[aabb.index].translation.y-=finder.best_bounds.ymin;}
 *extent=Rect{xmin:0.0,xmax:finder.best_bounds.size_x(),
  ymin:0.0,ymax:finder.best_bounds.size_y()};
 true}

/// xatlas-style brute-force placement against the occupancy bitmap.
/// Returns how many islands were packed, or 0 when not an improvement.
fn pack_island_xatlas(island_indices:&[UVAABBIsland],islands:&[PackIsland],scale:f32,
 margin:f32,params:&UVPackIslandParams,phis:&mut[UVPhi],extent:&mut Rect)->usize{
 if params.shape_method==ShapeMethod::Aabb{return 0;}
 let mut local_phis=vec![UVPhi::default();phis.len()];
 let mut occupancy=Occupancy::new(guess_initial_scale(islands,scale,margin));
 let mut local_extent=Rect{xmin:0.0,xmax:0.0,ymin:0.0,ymax:0.0};
 let square_milestone=((island_indices.len() as f64).sqrt()/4.0) as usize+2;
 let mut scan_line=0i32;
 let mut traced_islands=0usize;
 let mut i=0usize;
 let mut placed_can_rotate=true;
 let mut increase_scale_remaining=32i32;
 while i<island_indices.len(){
  if params.is_cancelled(){break;}
  while traced_islands<i{
   let idx=island_indices[traced_islands].index;
   let island=&islands[idx];
   let island_scale=if island.can_scale(params){scale}else{1.0};
   occupancy.trace_island(island,local_phis[idx],island_scale,margin,true);
   traced_islands+=1;}
  let idx=island_indices[i].index;
  let island=&islands[idx];
  if !island.can_translate(params){
   local_phis[idx]=UVPhi{
    translation:island.pivot-Vec2::new(params.udim_base_offset[0],params.udim_base_offset[1]),
    rotation:0.0};
   i+=1;placed_can_rotate=false;continue;}
  let island_scale=if island.can_scale(params){scale}else{1.0};
  let mut max_90_multiple=1;
  if island.can_rotate(params){
   if i>0&&i<50{max_90_multiple=4;}}
  else{placed_can_rotate=false;}
  let mut phi=UVPhi::default();
  for angle_90 in 0..max_90_multiple{
   phi=find_best_fit_for_island(island,scan_line,&mut occupancy,island_scale,
    angle_90,margin,params.target_aspect_y);
   if phi.is_valid(){break;}}
  if !phi.is_valid(){
   scan_line+=if i<10{1}else{2};
   let limit=occupancy.bitmap_radix as f32
    *params.target_aspect_y.min(1.0/params.target_aspect_y).sqrt();
   if (scan_line as f32)<limit{continue;}
   increase_scale_remaining-=1;
   if increase_scale_remaining<0{return 0;}
   scan_line=0;occupancy.increase_scale();traced_islands=0;continue;}
  local_phis[idx]=phi;i+=1;
  if i==square_milestone&&placed_can_rotate{
   if rotate_inside_square(&island_indices[..i],islands,params,scale,margin,
    &mut local_phis,&mut local_extent){
    scan_line=0;traced_islands=0;occupancy.clear();continue;}}
  let top_right=island.get_diagonal_support(island_scale,phi.rotation,margin)+phi.translation;
  local_extent.xmax=local_extent.xmax.max(top_right.x);
  local_extent.ymax=local_extent.ymax.max(top_right.y);
  if !is_larger(extent,&local_extent,params)&&i>=square_milestone{return 0;}
  if i<128||(i&31)==16{scan_line=0;}
  else{scan_line=(scan_line-25).max(0);}}
 if !is_larger(extent,&local_extent,params){return 0;}
 *extent=local_extent;
 for aabb in &island_indices[..i]{phis[aabb.index]=local_phis[aabb.index];}
 i}

fn pack_islands_scale_margin(islands:&[PackIsland],scale:f32,margin:f32,
 params:&UVPackIslandParams,phis:&mut[UVPhi])->f32{
 let all_can_rotate=can_rotate_all(islands,params);
 let mut aabbs:Vec<UVAABBIsland>=islands.iter().enumerate().map(|(i,island)|{
  let island_scale=if island.can_scale(params){scale}else{1.0};
  UVAABBIsland{index:i,aspect_y:island.aspect_y,
   uv_diagonal:Vec2::new(island.half_diagonal.x*2.0*island_scale+2.0*margin,
    island.half_diagonal.y*2.0*island_scale+2.0*margin)}}).collect();
 if all_can_rotate{
  aabbs.sort_by(|a,b|{
   let ta=islands[a.index].can_translate(params);
   let tb=islands[b.index].can_translate(params);
   if ta!=tb{return tb.cmp(&ta);}
   let(mut au,mut av)=(a.uv_diagonal.x*a.aspect_y,a.uv_diagonal.y);
   let(mut bu,mut bv)=(b.uv_diagonal.x*b.aspect_y,b.uv_diagonal.y);
   if au>av{std::mem::swap(&mut au,&mut av);}
   if bu>bv{std::mem::swap(&mut bu,&mut bv);}
   let diff_u=au-bu;let diff_v=(av-bv)+diff_u*0.05;
   if diff_v==0.0{return diff_u.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal).reverse();}
   diff_v.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal).reverse()});}
 else{
  aabbs.sort_by(|a,b|{
   let ta=islands[a.index].can_translate(params);
   let tb=islands[b.index].can_translate(params);
   if ta!=tb{return tb.cmp(&ta);}
   (b.uv_diagonal.x*b.uv_diagonal.y).partial_cmp(&(a.uv_diagonal.x*a.uv_diagonal.y))
    .unwrap_or(std::cmp::Ordering::Equal)});}
 let mut locked_bounds=Rect{xmin:0.0,xmax:0.0,ymin:0.0,ymax:0.0};
 let mut locked_count=0usize;
 for(i,aabb)in aabbs.iter().enumerate(){
  let island=&islands[aabb.index];
  if island.can_translate(params){break;}
  let bottom_left=island.pivot-island.half_diagonal;
  let top_right=island.pivot+island.half_diagonal;
  if i==0{locked_bounds=Rect{xmin:bottom_left.x,xmax:top_right.x,
   ymin:bottom_left.y,ymax:top_right.y};}
  else{locked_bounds.do_minmax(bottom_left);locked_bounds.do_minmax(top_right);}
  phis[aabb.index]=UVPhi{
   translation:island.pivot-Vec2::new(params.udim_base_offset[0],params.udim_base_offset[1]),
   rotation:0.0};
  locked_count=i+1;}
 let mut alpaca_cutoff=1024usize;
 if params.margin_method==MarginMethod::Fraction&&margin>0.0{alpaca_cutoff=81;}
 alpaca_cutoff=alpaca_cutoff.max(locked_count);
 let mut slow_len=alpaca_cutoff.min(islands.len());
 let mut extent=pack_islands_fast(locked_count,&locked_bounds,&aabbs[..slow_len],
  all_can_rotate,params.target_aspect_y,phis);
 let fast_extent=extent;
 if locked_count==0{
  pack_islands_optimal_pack(&aabbs[..slow_len],params,phis,&mut extent);
  pack_island_box_pack_2d(&aabbs[..slow_len],params,phis,&mut extent);}
 let max_xatlas=pack_island_xatlas(&aabbs[..slow_len],islands,scale,margin,params,phis,&mut extent);
 if max_xatlas>0{slow_len=max_xatlas;}
 if all_can_rotate&&aabbs.len()>slow_len{
  rotate_inside_square(&aabbs[..slow_len],islands,params,scale,margin,phis,&mut extent);}
 if extent==fast_extent{slow_len=locked_count;extent=locked_bounds;}
 let final_extent=pack_islands_fast(slow_len,&extent,&aabbs,all_can_rotate,
  params.target_aspect_y,phis);
 get_aspect_scaled_extent(&final_extent,params)}

fn pack_islands_margin_fraction(islands:&mut[PackIsland],margin_fraction:f32,
 rescale_margin:bool,params:&UVPackIslandParams)->f32{
 let mut scale_low=0.0f32;let mut value_low=0.0f32;
 let mut scale_high=0.0f32;let mut value_high=0.0f32;
 let mut phis_a=vec![UVPhi::default();islands.len()];
 let mut phis_b=vec![UVPhi::default();islands.len()];
 let mut phis_low_is_a:Option<bool>=None;
 let min_scale_roundoff=1e-5f32;
 for iteration in 0..25{
  let mut scale=1.0f32;
  if iteration==0{}
  else if scale_low==0.0{scale=scale_high*0.1;}
  else if scale_high==0.0{scale=scale_low*10.0;}
  else{
   if scale_high<scale_low*1.0001{break;}
   scale=(scale_low.sqrt()*value_high-scale_high.sqrt()*value_low)/(value_high-value_low);
   scale*=scale;
   if iteration&1==1{scale=(scale*(scale_low*scale_high).sqrt()).sqrt();}}
  scale=scale.max(min_scale_roundoff);
  let target_is_a=phis_low_is_a!=Some(true);
  let margin=if rescale_margin{margin_fraction*scale}else{margin_fraction};
  let max_uv={
   let phis=if target_is_a{&mut phis_a}else{&mut phis_b};
   pack_islands_scale_margin(islands,scale,margin,params,phis)/params.target_extent};
  let value=max_uv.sqrt()-1.0;
  if value<=0.0{
   scale_low=scale;value_low=value;phis_low_is_a=Some(target_is_a);
   if value==0.0{break;}}
  else{
   scale_high=scale;value_high=value;
   if scale==min_scale_roundoff{scale_low=scale;break;}
   if phis_low_is_a.is_none(){phis_low_is_a=Some(target_is_a);}}}
 if let Some(is_a)=phis_low_is_a{
  let phis=if is_a{&phis_a}else{&phis_b};
  for(i,island)in islands.iter_mut().enumerate(){
   let island_scale=if island.can_scale(params){scale_low}else{1.0};
   island.place(island_scale,phis[i]);}}
 scale_low}

fn calc_margin_from_aabb_length_sum(islands:&[PackIsland],params:&UVPackIslandParams)->f32{
 let mut sum=0.0f64;
 for island in islands{
  let w=island.half_diagonal.x*2.0;let h=island.half_diagonal.y*2.0;
  sum+=(w*h).sqrt() as f64;}
 (params.margin as f64*sum*0.1) as f32}

fn overlap_aabb(pivot_a:Vec2,half_a:Vec2,pivot_b:Vec2,half_b:Vec2)->bool{
 !(pivot_a.x+half_a.x<=pivot_b.x-half_b.x
  ||pivot_a.y+half_a.y<=pivot_b.y-half_b.y
  ||pivot_b.x+half_b.x<=pivot_a.x-half_a.x
  ||pivot_b.y+half_b.y<=pivot_a.y-half_a.y)}
fn segments_intersect(p1:Vec2,p2:Vec2,p3:Vec2,p4:Vec2)->bool{
 let d1=p2-p1;let d2=p4-p3;
 let denom=d1.x*d2.y-d1.y*d2.x;
 if denom.abs()<1e-12{return false;}
 let t=((p3.x-p1.x)*d2.y-(p3.y-p1.y)*d2.x)/denom;
 let u=((p3.x-p1.x)*d1.y-(p3.y-p1.y)*d1.x)/denom;
 (0.0..=1.0).contains(&t)&&(0.0..=1.0).contains(&u)}
fn point_in_triangle(p:Vec2,a:Vec2,b:Vec2,c:Vec2)->bool{
 let d1=dist_signed_squared_to_edge(p,a,b);
 let d2=dist_signed_squared_to_edge(p,b,c);
 let d3=dist_signed_squared_to_edge(p,c,a);
 (d1>=0.0&&d2>=0.0&&d3>=0.0)||(d1<=0.0&&d2<=0.0&&d3<=0.0)}
fn tri_tri_overlap(a:&[Vec2;3],b:&[Vec2;3])->bool{
 for i in 0..3{for j in 0..3{
  if segments_intersect(a[i],a[(i+1)%3],b[j],b[(j+1)%3]){return true;}}}
 point_in_triangle(a[0],b[0],b[1],b[2])||point_in_triangle(b[0],a[0],a[1],a[2])}

struct OverlapMerger;
impl OverlapMerger{
 fn overlap(a:&PackIsland,b:&PackIsland)->bool{
  if a.aspect_y!=b.aspect_y{return false;}
  if !overlap_aabb(a.pivot,a.half_diagonal,b.pivot,b.half_diagonal){return false;}
  for ta in a.triangle_vertices.chunks_exact(3){
   for tb in b.triangle_vertices.chunks_exact(3){
    if tri_tri_overlap(&[ta[0],ta[1],ta[2]],&[tb[0],tb[1],tb[2]]){return true;}}}
  false}
 fn pack_islands_overlap(islands:&mut[PackIsland],params:&UVPackIslandParams)->f32{
  for island in islands.iter_mut(){island.calculate_pivot();}
  // Union-find over overlapping islands.
  let n=islands.len();
  let mut parent:Vec<usize>=(0..n).collect();
  fn find(parent:&mut[usize],mut x:usize)->usize{
   while parent[x]!=x{parent[x]=parent[parent[x]];x=parent[x];}x}
  for i in 0..n{for j in i+1..n{
   if Self::overlap(&islands[i],&islands[j]){
    let(ri,rj)=(find(&mut parent,i),find(&mut parent,j));
    if ri!=rj{parent[rj]=ri;}}}}
  let mut groups:Vec<Vec<usize>>=Vec::new();
  for i in 0..n{
   let root=find(&mut parent,i);
   if let Some(g)=groups.iter_mut().find(|g|find(&mut parent,g[0])==root){g.push(i);}
   else{groups.push(vec![i]);}}
  let mut sub_islands:Vec<PackIsland>=Vec::new();
  for group in &groups{
   let mut merged=PackIsland::new();
   merged.aspect_y=islands[group[0]].aspect_y;
   merged.caller_index=-1;
   merged.pinned=group.iter().any(|&i|islands[i].pinned);
   for &i in group{
    for tri in islands[i].triangle_vertices.chunks_exact(3){
     merged.add_triangle(tri[0],tri[1],tri[2]);}}
   merged.calculate_pivot();
   sub_islands.push(merged);}
  let mut sub_params=params.clone();sub_params.merge_overlap=false;
  let result=pack_islands(&mut sub_islands,&sub_params);
  for(group,merged)in groups.iter().zip(&sub_islands){
   for &i in group{
    islands[i].angle=merged.angle;
    islands[i].pre_translate=merged.pre_translate;
    islands[i].pre_rotate_sincos=merged.pre_rotate_sincos;
    if merged.pinned{islands[i].pinned=true;}}}
  result}
}

pub fn pack_islands(islands:&mut[PackIsland],params:&UVPackIslandParams)->f32{
 debug_assert!(params.margin>=0.0&&params.target_aspect_y>=0.0);
 if islands.is_empty(){return 1.0;}
 if params.merge_overlap{return OverlapMerger::pack_islands_overlap(islands,params);}
 for island in islands.iter_mut(){island.finalize_geometry(params);}
 let can_scale_count=islands.iter().filter(|i|i.can_scale(params)).count();
 let can_translate_count=islands.iter().filter(|i|i.can_translate(params)).count();
 if can_translate_count==0{return 1.0;}
 if params.margin_method==MarginMethod::Fraction&&params.margin>0.0&&can_scale_count>0{
  return pack_islands_margin_fraction(islands,params.margin,false,params);}
 let mut margin=params.margin;
 match params.margin_method{
  MarginMethod::Add=>{}
  MarginMethod::Scaled=>{margin=calc_margin_from_aabb_length_sum(islands,params);}
  MarginMethod::Fraction=>{}}
 if can_scale_count>0&&can_scale_count!=islands.len(){
  return pack_islands_margin_fraction(islands,margin,true,params);}
 let mut phis=vec![UVPhi::default();islands.len()];
 let scale=1.0f32;
 let max_uv=pack_islands_scale_margin(islands,scale,margin,params,&mut phis);
 let result=if can_scale_count>0&&max_uv>1e-14{params.target_extent/max_uv}else{1.0};
 for(i,island)in islands.iter_mut().enumerate(){island.place(scale,phis[i]);}
 result}

#[cfg(test)]
mod tests{
 use super::*;
 fn square(size:f32)->PackIsland{
  let mut island=PackIsland::new();
  island.add_polygon(&[Vec2::ZERO,Vec2::new(size,0.0),Vec2::new(size,size),Vec2::new(0.0,size)]);
  island}
 #[test]
 fn empty_and_locked(){
  assert_eq!(pack_islands(&mut[],&UVPackIslandParams::default()),1.0);
  let mut islands=vec![square(1.0)];
  islands[0].pinned=true;
  let params=UVPackIslandParams{pin_method:PinMethod::LockAll,..Default::default()};
  assert_eq!(pack_islands(&mut islands,&params),1.0);}
 #[test]
 fn packs_squares(){
  let mut islands:Vec<PackIsland>=(0..4).map(|_|square(0.4)).collect();
  let params=UVPackIslandParams{margin:0.0,margin_method:MarginMethod::Add,..Default::default()};
  let scale=pack_islands(&mut islands,&params);
  assert!(scale>0.0);
  for island in &islands{assert!(island.pre_translate.x.is_finite());}}
 #[test]
 fn convex_shape_and_rotation(){
  let mut islands:Vec<PackIsland>=(0..3).map(|_|square(0.3)).collect();
  let params=UVPackIslandParams{margin:0.01,margin_method:MarginMethod::Add,
   shape_method:ShapeMethod::Convex,rotate_method:RotationMethod::Any,..Default::default()};
  assert!(pack_islands(&mut islands,&params)>0.0);}
 #[test]
 fn margin_fraction(){
  let mut islands:Vec<PackIsland>=(0..2).map(|_|square(0.4)).collect();
  let params=UVPackIslandParams{margin:0.05,margin_method:MarginMethod::Fraction,..Default::default()};
  let scale=pack_islands(&mut islands,&params);
  assert!(scale>0.0&&scale<10.0);}
 #[test]
 fn hull_and_polyfill(){
  let hull=convex_hull_2d(&[Vec2::ZERO,Vec2::new(1.0,0.0),Vec2::new(1.0,1.0),
   Vec2::new(0.0,1.0),Vec2::new(0.5,0.5)]);
  assert_eq!(hull.len(),4);
  assert_eq!(polyfill_calc(&hull).len(),2);}
}
