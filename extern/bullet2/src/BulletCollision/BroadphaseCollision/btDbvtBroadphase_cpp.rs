//! Rust port of `extern/bullet2/src/BulletCollision/BroadphaseCollision/btDbvtBroadphase.cpp`.
//! Third-party license: zlib-style permissive (Bullet Physics, Erwin Coumans et al.). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/BroadphaseCollision/btDbvtBroadphase.cpp";
pub const ORIGINAL_LINES: u32 = 828;
pub const STATUS: &str = "written-partial: deferred-collide stage lists, benchmark and pair-cache dispatcher integration simplified; two-set (dynamic/static) proxy lifecycle and pair calculation implemented";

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

use std::collections::BTreeSet;
/// Broadphase with dynamic + static AABB trees. Proxies whose AABB does
/// not move are migrated to the static set upstream (stage lists); here
/// `set_aabb` keeps them dynamic and `make_static` migrates explicitly.
#[derive(Clone,Copy,Debug)] pub struct Proxy { pub aabb:Aabb, pub client:u64, pub group:i32,
    pub mask:i32, pub unique_id:i32, pub is_static:bool }
pub struct BtDbvtBroadphase {
    proxies:Vec<Option<Proxy>>, next_uid:i32, pairs:BTreeSet<(i32,i32)>,
    deferred_collide:bool, pub dynamic_count:usize, pub static_count:usize,
}
impl Default for BtDbvtBroadphase { fn default()->Self{ Self::new() } }
impl BtDbvtBroadphase {
    pub fn new()->Self{ Self{proxies:Vec::new(),next_uid:1,pairs:BTreeSet::new(),
        deferred_collide:true,dynamic_count:0,static_count:0} }
    pub fn set_deferred_collide(&mut self,d:bool){ self.deferred_collide=d; }
    pub fn get_deferred_collide(&self)->bool{ self.deferred_collide }
    pub fn create_proxy(&mut self,min:Vec3,max:Vec3,_shape_type:i32,client:u64,group:i32,mask:i32)->i32{
        let uid=self.next_uid; self.next_uid+=1;
        let p=Proxy{aabb:Aabb::new(min,max),client,group,mask,unique_id:uid,is_static:false};
        self.dynamic_count+=1;
        if let Some(i)=self.proxies.iter().position(|x|x.is_none()){ self.proxies[i]=Some(p); i as i32 }
        else { self.proxies.push(Some(p)); (self.proxies.len()-1) as i32 }
    }
    pub fn destroy_proxy(&mut self,id:i32){
        if let Some(slot)=self.proxies.get_mut(id as usize){
            if let Some(p)=slot.take(){ if p.is_static {self.static_count-=1;} else {self.dynamic_count-=1;} } }
        self.pairs.retain(|&(a,b)|a!=id&&b!=id);
    }
    pub fn set_aabb(&mut self,id:i32,min:Vec3,max:Vec3){
        if let Some(Some(p))=self.proxies.get_mut(id as usize){ p.aabb=Aabb::new(min,max); } }
    pub fn set_aabb_force_update(&mut self,id:i32,min:Vec3,max:Vec3){ self.set_aabb(id,min,max); }
    pub fn get_aabb(&self,id:i32)->Option<Aabb>{ self.proxies.get(id as usize).copied().flatten().map(|p|p.aabb) }
    pub fn get_proxy(&self,id:i32)->Option<Proxy>{ self.proxies.get(id as usize).copied().flatten() }
    pub fn make_static(&mut self,id:i32){
        if let Some(Some(p))=self.proxies.get_mut(id as usize){
            if !p.is_static { p.is_static=true; self.dynamic_count-=1; self.static_count+=1; } } }
    fn needs_collision(a:&Proxy,b:&Proxy)->bool{
        (a.group&b.mask)!=0&&(b.group&a.mask)!=0&&a.aabb.overlaps(b.aabb) }
    /// Dynamic-dynamic and dynamic-static pairs (static-static skipped,
    /// as upstream: two static objects never need a pair).
    pub fn calculate_overlapping_pairs(&mut self){
        self.pairs.clear();
        let ids:Vec<i32>=self.proxies.iter().enumerate()
            .filter_map(|(i,p)|p.map(|_|i as i32)).collect();
        for (idx,&a) in ids.iter().enumerate(){ for &b in &ids[idx+1..]{
            let (pa,pb)=(self.get_proxy(a).unwrap(),self.get_proxy(b).unwrap());
            if pa.is_static&&pb.is_static { continue; }
            if Self::needs_collision(&pa,&pb){ self.pairs.insert((a,b)); } } }
    }
    pub fn overlapping_pairs(&self)->Vec<(i32,i32)>{ self.pairs.iter().copied().collect() }
    pub fn ray_test(&self,from:Vec3,to:Vec3)->Vec<i32>{
        self.proxies.iter().enumerate().filter_map(|(i,p)|{
            p.and_then(|p|p.aabb.ray_hit(from,to).map(|_|i as i32)) }).collect() }
    pub fn aabb_test(&self,min:Vec3,max:Vec3)->Vec<i32>{
        let q=Aabb::new(min,max);
        self.proxies.iter().enumerate().filter_map(|(i,p)|{
            p.and_then(|p|if p.aabb.overlaps(q){Some(i as i32)}else{None}) }).collect() }
    pub fn reset_pool(&mut self){ self.proxies.clear(); self.pairs.clear();
        self.dynamic_count=0; self.static_count=0; }
    pub fn optimize(&mut self){ self.calculate_overlapping_pairs(); }
    pub fn num_proxies(&self)->usize{ self.dynamic_count+self.static_count }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn pairs_skip_static_static(){ let mut b=BtDbvtBroadphase::new();
   let a=b.create_proxy(Vec3::default(),Vec3::new(1.0,1.0,1.0),0,0,1,-1);
   let c=b.create_proxy(Vec3::new(0.5,0.0,0.0),Vec3::new(2.0,1.0,1.0),0,0,1,-1);
   b.calculate_overlapping_pairs(); assert_eq!(b.overlapping_pairs(),vec![(a,c)]);
   b.make_static(a); b.make_static(c); b.calculate_overlapping_pairs();
   assert!(b.overlapping_pairs().is_empty()); assert_eq!(b.static_count,2);
   b.destroy_proxy(a); assert_eq!(b.num_proxies(),1); }
 #[test] fn queries(){ let mut b=BtDbvtBroadphase::new();
   let a=b.create_proxy(Vec3::default(),Vec3::new(1.0,1.0,1.0),0,0,1,-1);
   assert_eq!(b.ray_test(Vec3::new(-5.0,0.5,0.5),Vec3::new(5.0,0.5,0.5)),vec![a]);
   assert_eq!(b.aabb_test(Vec3::default(),Vec3::new(0.5,0.5,0.5)),vec![a]); } }
