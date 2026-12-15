//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btBroadphaseInterface.h`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btBroadphaseInterface.h";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)] pub struct Vec3 { pub x:f64, pub y:f64, pub z:f64 }
impl Vec3 {
    pub fn new(x:f64,y:f64,z:f64)->Self{ Self{x,y,z} }
    pub fn axis(self,i:usize)->f64{ [self.x,self.y,self.z][i] }
    pub fn min(self,o:Self)->Self{ Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z)) }
    pub fn max(self,o:Self)->Self{ Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z)) }
    pub fn add(self,o:Self)->Self{ Self::new(self.x+o.x,self.y+o.y,self.z+o.z) }
    pub fn sub(self,o:Self)->Self{ Self::new(self.x-o.x,self.y-o.y,self.z-o.z) }
    pub fn scale(self,s:f64)->Self{ Self::new(self.x*s,self.y*s,self.z*s) }
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Aabb { pub min:Vec3, pub max:Vec3 }
impl Aabb {
    pub fn new(min:Vec3,max:Vec3)->Self{ Self{min:min.min(max),max:min.max(max)} }
    pub fn overlaps(self,o:Self)->bool{
        self.min.x<=o.max.x&&o.min.x<=self.max.x&&self.min.y<=o.max.y&&o.min.y<=self.max.y&&self.min.z<=o.max.z&&o.min.z<=self.max.z }
    pub fn contains(self,o:Self)->bool{ self.min.x<=o.min.x&&self.min.y<=o.min.y&&self.min.z<=o.min.z&&self.max.x>=o.max.x&&self.max.y>=o.max.y&&self.max.z>=o.max.z }
    pub fn merged(self,o:Self)->Self{ Self{min:self.min.min(o.min),max:self.max.max(o.max)} }
    pub fn volume(self)->f64{ let d=self.max.sub(self.min); (d.x.max(0.0))*(d.y.max(0.0))*(d.z.max(0.0)) }
    pub fn surface_area(self)->f64{ let d=self.max.sub(self.min); 2.0*(d.x*d.y+d.y*d.z+d.z*d.x).max(0.0) }
    pub fn expanded(self,margin:f64)->Self{ Self{min:self.min.sub(Vec3::new(margin,margin,margin)),max:self.max.add(Vec3::new(margin,margin,margin))} }
    pub fn center(self)->Vec3{ self.min.add(self.max).scale(0.5) }
    /// Slab ray test; returns entry fraction in [0,1] along from->to.
    pub fn ray_hit(self,from:Vec3,to:Vec3)->Option<f64>{
        let dir=to.sub(from); let mut tmin=0.0f64; let mut tmax=1.0f64;
        for i in 0..3 { let (o,d,lo,hi)=(from.axis(i),dir.axis(i),self.min.axis(i),self.max.axis(i));
            if d.abs()<1e-12 { if o<lo||o>hi {return None;} }
            else { let mut t1=(lo-o)/d; let mut t2=(hi-o)/d; if t1>t2 {std::mem::swap(&mut t1,&mut t2);}
                   tmin=tmin.max(t1); tmax=tmax.min(t2); if tmin>tmax {return None;} } }
        Some(tmin)
    }
}

pub trait BtBroadphaseAabbCallback { fn process(&mut self,proxy_id:i32)->bool; }
pub trait BtBroadphaseRayCallback { fn process(&mut self,proxy_id:i32)->bool; }
/// Broadphase interface: proxy lifecycle, pair calculation, ray/AABB queries.
pub trait BtBroadphaseInterface {
    fn create_proxy(&mut self,aabb_min:Vec3,aabb_max:Vec3,shape_type:i32,user_ptr:u64,group:i32,mask:i32)->i32;
    fn destroy_proxy(&mut self,proxy_id:i32);
    fn set_aabb(&mut self,proxy_id:i32,aabb_min:Vec3,aabb_max:Vec3);
    fn get_aabb(&self,proxy_id:i32)->Option<(Vec3,Vec3)>;
    fn ray_test(&self,from:Vec3,to:Vec3,callback:&mut dyn BtBroadphaseRayCallback);
    fn aabb_test(&self,aabb_min:Vec3,aabb_max:Vec3,callback:&mut dyn BtBroadphaseAabbCallback);
    fn calculate_overlapping_pairs(&mut self);
    fn get_overlapping_pair_cache(&self)->Vec<(i32,i32)>;
    fn reset_pool(&mut self);
    fn print_stats(&self)->String{ String::new() }
}
/// Reference brute-force implementation of the interface (pair cache =
/// all filtered overlapping pairs), used to validate faster broadphases.
#[derive(Default)] pub struct SimpleBroadphaseRef { proxies:Vec<Option<(Aabb,i32,i32)>>, pairs:Vec<(i32,i32)> }
impl BtBroadphaseInterface for SimpleBroadphaseRef {
    fn create_proxy(&mut self,min:Vec3,max:Vec3,_t:i32,_u:u64,g:i32,m:i32)->i32{
        self.proxies.push(Some((Aabb::new(min,max),g,m))); (self.proxies.len()-1) as i32 }
    fn destroy_proxy(&mut self,id:i32){ if let Some(p)=self.proxies.get_mut(id as usize){ *p=None; } }
    fn set_aabb(&mut self,id:i32,min:Vec3,max:Vec3){
        if let Some(Some(p))=self.proxies.get_mut(id as usize){ p.0=Aabb::new(min,max); } }
    fn get_aabb(&self,id:i32)->Option<(Vec3,Vec3)>{
        self.proxies.get(id as usize).copied().flatten().map(|p|(p.0.min,p.0.max)) }
    fn ray_test(&self,from:Vec3,to:Vec3,cb:&mut dyn BtBroadphaseRayCallback){
        for (i,p) in self.proxies.iter().enumerate(){ if let Some((a,_,_))=p {
            if a.ray_hit(from,to).is_some()&&!cb.process(i as i32){ return; } } } }
    fn aabb_test(&self,min:Vec3,max:Vec3,cb:&mut dyn BtBroadphaseAabbCallback){
        let q=Aabb::new(min,max);
        for (i,p) in self.proxies.iter().enumerate(){ if let Some((a,_,_))=p {
            if a.overlaps(q)&&!cb.process(i as i32){ return; } } } }
    fn calculate_overlapping_pairs(&mut self){
        self.pairs.clear();
        for i in 0..self.proxies.len(){ for j in i+1..self.proxies.len(){
            if let (Some(a),Some(b))=(self.proxies[i],self.proxies[j]){
                if a.0.overlaps(b.0)&&(a.1&b.2)!=0&&(b.1&a.2)!=0 { self.pairs.push((i as i32,j as i32)); } } } } }
    fn get_overlapping_pair_cache(&self)->Vec<(i32,i32)>{ self.pairs.clone() }
    fn reset_pool(&mut self){ self.proxies.clear(); self.pairs.clear(); }
}
#[cfg(test)] mod tests { use super::*;
 struct Collect(Vec<i32>); impl BtBroadphaseAabbCallback for Collect{ fn process(&mut self,id:i32)->bool{ self.0.push(id); true } }
 #[test] fn iface(){ let mut b=SimpleBroadphaseRef::default();
   let a=b.create_proxy(Vec3::default(),Vec3::new(1.0,1.0,1.0),0,0,1,-1);
   let _c=b.create_proxy(Vec3::new(0.5,0.0,0.0),Vec3::new(2.0,1.0,1.0),0,0,1,-1);
   b.calculate_overlapping_pairs(); assert_eq!(b.get_overlapping_pair_cache().len(),1);
   let mut col=Collect(Vec::new()); b.aabb_test(Vec3::default(),Vec3::new(0.1,0.1,0.1),&mut col);
   assert_eq!(col.0,vec![a]); b.destroy_proxy(a); b.calculate_overlapping_pairs();
   assert!(b.get_overlapping_pair_cache().is_empty()); } }
