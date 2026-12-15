//! Rust port of Bullet LinearMath `btReducedVector.cpp` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btReducedVector.cpp";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn neg(self)->Self{Self::new(-self.x,-self.y,-self.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn length2(self)->f32{self.dot(self)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TwoInts{pub a:i32,pub b:i32}
impl PartialOrd for TwoInts{
 fn partial_cmp(&self,o:&Self)->Option<std::cmp::Ordering>{self.b.partial_cmp(&o.b)}}
/// btReducedVector: sparse vector of Vec3 blocks (CG projection helper).
/// Invariant: indices sorted ascending, all < size, no near-zero blocks
/// after simplify().
#[derive(Clone,Debug,Default,PartialEq)]
pub struct BtReducedVector{
 pub indices:Vec<i32>,pub vecs:Vec<Vec3>,pub size:i32}
impl BtReducedVector{
 pub fn new(size:i32)->Self{Self{indices:vec![],vecs:vec![],size}}
 pub fn from_parts(size:i32,mut pairs:Vec<(i32,Vec3)>)->Self{
  pairs.sort_by_key(|p|p.0);
  let mut v=Self::new(size);
  for (i,vec) in pairs{
   if v.indices.last()==Some(&i){
    let last=v.vecs.last_mut().unwrap();*last=last.add(vec);}
   else{v.indices.push(i);v.vecs.push(vec);}}
  v.simplify();v}
 pub fn simplify(&mut self){
  let mut idx=Vec::new();let mut vecs=Vec::new();
  for (i,v) in self.indices.iter().zip(&self.vecs){
   if v.length2()>f32::EPSILON{idx.push(*i);vecs.push(*v);}}
  self.indices=idx;self.vecs=vecs;}
 pub fn get(&self,index:i32)->Vec3{
  match self.indices.binary_search(&index){
   Ok(i)=>self.vecs[i],Err(_)=>Vec3::default()}}
 pub fn set(&mut self,index:i32,value:Vec3){
  match self.indices.binary_search(&index){
   Ok(i)=>self.vecs[i]=value,
   Err(i)=>{self.indices.insert(i,index);self.vecs.insert(i,value);}}
  self.simplify();}
 pub fn add(&self,o:&Self)->Self{self.combine(o,1.0)}
 pub fn sub(&self,o:&Self)->Self{self.combine(o,-1.0)}
 fn combine(&self,o:&Self,sign:f32)->Self{
  let mut ret=Self::new(self.size.max(o.size));
  let(mut i,mut j)=(0,0);
  while i<self.indices.len()&&j<o.indices.len(){
   if self.indices[i]<o.indices[j]{
    ret.indices.push(self.indices[i]);ret.vecs.push(self.vecs[i]);i+=1;}
   else if self.indices[i]>o.indices[j]{
    ret.indices.push(o.indices[j]);ret.vecs.push(o.vecs[j].scale(sign));j+=1;}
   else{ret.indices.push(self.indices[i]);
    ret.vecs.push(self.vecs[i].add(o.vecs[j].scale(sign)));i+=1;j+=1;}}
  while i<self.indices.len(){ret.indices.push(self.indices[i]);ret.vecs.push(self.vecs[i]);i+=1;}
  while j<o.indices.len(){ret.indices.push(o.indices[j]);ret.vecs.push(o.vecs[j].scale(sign));j+=1;}
  ret.simplify();ret}
 pub fn neg(&self)->Self{self.scale(-1.0)}
 pub fn scale(&self,s:f32)->Self{
  let mut r=Self{indices:self.indices.clone(),
   vecs:self.vecs.iter().map(|v|v.scale(s)).collect(),size:self.size};
  r.simplify();r}
 pub fn dot(&self,o:&Self)->f32{
  let(mut i,mut j,mut sum)=(0,0,0.0f32);
  while i<self.indices.len()&&j<o.indices.len(){
   match self.indices[i].cmp(&o.indices[j]){
    std::cmp::Ordering::Less=>i+=1,
    std::cmp::Ordering::Greater=>j+=1,
    std::cmp::Ordering::Equal=>{sum+=self.vecs[i].dot(o.vecs[j]);i+=1;j+=1;}}}
  sum}
 pub fn norm2(&self)->f32{self.vecs.iter().map(|v|v.length2()).sum()}
 pub fn norm(&self)->f32{self.norm2().sqrt()}
 /// Expand to dense blocks (size entries).
 pub fn to_dense(&self)->Vec<Vec3>{
  let mut out=vec![Vec3::default();self.size.max(0) as usize];
  for (i,v) in self.indices.iter().zip(&self.vecs){
   if *i>=0&&(*i as usize)<out.len(){out[*i as usize]=*v;}}
  out}
 pub fn nnz(&self)->usize{self.indices.len()}
}

#[cfg(test)]
mod tests{use super::*;
 #[test]fn sparse_algebra(){
  let a=BtReducedVector::from_parts(4,vec![(2,Vec3::new(0.0,1.0,0.0)),(0,Vec3::new(1.0,0.0,0.0))]);
  let b=BtReducedVector::from_parts(4,vec![(0,Vec3::new(-1.0,0.0,0.0)),(3,Vec3::new(0.0,0.0,2.0))]);
  let c=a.add(&b);
  assert_eq!(c.indices,vec![2,3]); // cancellation simplified away
  assert_eq!(a.dot(&b),-1.0);
  assert_eq!(c.to_dense()[3],Vec3::new(0.0,0.0,2.0));
  assert!((a.norm()-std::f32::consts::SQRT_2).abs()<1e-6);}}
