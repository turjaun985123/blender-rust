//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/SteerableViewMap.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/SteerableViewMap.cpp";
pub const ORIGINAL_LINES: u32 = 296;
pub const STATUS: &str = "written-partial: pyramid building is box-downsample stand-in for Gaussian pyramid; file saving omitted";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Debug,Default)]
pub struct GrayImage{pub width:usize,pub height:usize,pub pixels:Vec<f32>}
impl GrayImage{
 pub fn new(w:usize,h:usize)->Self{Self{width:w,height:h,pixels:vec![0.0;w*h]}}
 pub fn pixel(&self,x:i32,y:i32)->f32{
  if x>=0&&y>=0&&(x as usize)<self.width&&(y as usize)<self.height{
   self.pixels[y as usize*self.width+x as usize]}else{0.0}}
 pub fn downsample(&self)->GrayImage{
  let w=(self.width/2).max(1);let h=(self.height/2).max(1);let mut out=GrayImage::new(w,h);
  for y in 0..h{for x in 0..w{let mut s=0.0;let mut n=0;
   for dy in 0..2{for dx in 0..2{s+=self.pixel((2*x+dx)as i32,(2*y+dy)as i32);n+=1;}}
   out.pixels[y*w+x]=s/n as f32;}}
  out}}
#[derive(Clone,Debug)]
pub struct Steerable{pub nb_orientations:u32,pub bound:f64,pub directions:Vec<Vec2>,
 pub pyramids:Vec<Vec<GrayImage>>,pub complete:Vec<GrayImage>,pub edge_weights:Vec<Vec<f64>>}
impl Steerable{
 pub fn new(nb:u32)->Self{let n=nb.max(1);
  Self{nb_orientations:n,bound:(std::f64::consts::PI/n as f64).cos(),
   directions:(0..n).map(|i|{let a=i as f64*std::f64::consts::PI/n as f64;[a.cos(),a.sin()]}).collect(),
   pyramids:Vec::new(),complete:Vec::new(),edge_weights:Vec::new()}}
 /// cos(N/2 * acos(dot)) when dot exceeds bound, else 0.
 pub fn compute_weight(&self,dir:Vec2,orientation:u32)->f64{
  let d=self.directions[(orientation%self.nb_orientations)as usize];
  let dot=dir[0]*d[0]+dir[1]*d[1];
  if dot<=self.bound{return 0.0;}
  (self.nb_orientations as f64/2.0*dot.clamp(-1.0,1.0).acos()).cos()}
 pub fn add_fedge(&mut self,a:Vec2,b:Vec2)->Vec<f64>{
  let d=[b[0]-a[0],b[1]-a[1]];let norm=(d[0]*d[0]+d[1]*d[1]).sqrt();
  let dir=if norm<1.0e-6{[0.0,0.0]}else{[d[0]/norm,d[1]/norm]};
  let w:Vec<f64>=(0..self.nb_orientations).map(|i|self.compute_weight(dir,i)).collect();
  self.edge_weights.push(w.clone());w}
 pub fn svm_number(&self,dir:Vec2)->u32{
  let norm=(dir[0]*dir[0]+dir[1]*dir[1]).sqrt();
  if norm<1.0e-6{return 0;}
  let dir=[dir[0]/norm,dir[1]/norm];
  let mut best=0u32;let mut maxw=f64::MIN;
  for i in 0..self.nb_orientations{let w=self.compute_weight(dir,i).abs();
   if w>maxw{maxw=w;best=i;}}
  best}
 pub fn svm_number_for_edge(&self,id:usize)->u32{
  match self.edge_weights.get(id){None=>0,Some(w)=>{
   w.iter().enumerate().max_by(|a,b|a.1.abs().partial_cmp(&b.1.abs()).unwrap())
    .map(|(i,_)|i as u32).unwrap_or(0)}}}
 pub fn build_images_pyramids(&mut self,bases:&[GrayImage],levels:usize,_sigma:f32){
  self.pyramids=bases.iter().map(|base|{let mut pyr=vec![base.clone()];
   for _ in 1..levels.max(1){let next=pyr.last().unwrap().downsample();pyr.push(next);}pyr}).collect();
  // Complete map: sum of orientation bases per level.
  self.complete=Vec::new();
  if let Some(first)=self.pyramids.first(){
   for level in 0..first.len(){
    let mut img=first[level].clone();
    for pyr in self.pyramids.iter().skip(1){
     if let Some(other)=pyr.get(level){
      for(i,p)in img.pixels.iter_mut().enumerate(){*p+=other.pixels.get(i).copied().unwrap_or(0.0);}}}
    self.complete.push(img);}}}
 pub fn read_pixel(&self,orientation:u32,level:usize,x:i32,y:i32)->f32{
  match self.pyramids.get(orientation as usize).and_then(|p|p.get(level)){
   None=>0.0,Some(img)=>img.pixel(x,img.height as i32-1-y)/32.0}}
 pub fn read_complete_pixel(&self,level:usize,x:i32,y:i32)->f32{
  match self.complete.get(level){None=>0.0,Some(img)=>img.pixel(x,img.height as i32-1-y)/32.0}}
 pub fn build(&mut self){}
 pub fn reset(&mut self){self.pyramids.clear();self.complete.clear();self.edge_weights.clear();}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn weights_and_pyramid(){let mut s=Steerable::new(4);
  assert!((s.compute_weight([1.0,0.0],0)-1.0).abs()<1e-12);
  assert_eq!(s.svm_number([0.0,1.0]),2);
  let mut img=GrayImage::new(4,4);img.pixels.iter_mut().for_each(|p|*p=32.0);
  s.build_images_pyramids(&[img],2,1.0);
  assert_eq!(s.complete.len(),2);assert_eq!(s.read_complete_pixel(0,0,0),1.0);}}
