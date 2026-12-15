//! Volume stack enter/exit, homogeneity, step size, sample method.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/volume_stack.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/volume_stack.h";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str = "written";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Spectrum=[f32;3];
pub const PI:f32=std::f32::consts::PI; pub const TAU:f32=std::f32::consts::TAU;
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn mul(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn neg(a:Vec3)->Vec3{scale(a,-1.0)}
pub fn dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn len2(a:Vec3)->f32{dot(a,a)} pub fn length(a:Vec3)->f32{len2(a).sqrt()}
pub fn normalize(a:Vec3)->Vec3{let l=length(a);if l>0.0{scale(a,1.0/l)}else{a}}
pub fn clampf(x:f32,lo:f32,hi:f32)->f32{x.max(lo).min(hi)}
pub fn saturate(x:f32)->f32{clampf(x,0.0,1.0)}
pub fn smoothstep(x:f32)->f32{let t=saturate(x);t*t*(3.0-2.0*t)}
pub fn orthonormals(n:Vec3)->(Vec3,Vec3){let a=if n[2].abs()<0.9{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};let t=normalize(cross(a,n));(t,cross(n,t))}
pub fn to_global(local:Vec3,x:Vec3,y:Vec3,z:Vec3)->Vec3{add(add(scale(x,local[0]),scale(y,local[1])),scale(z,local[2]))}
pub fn sample_uniform_disk(r:Vec2)->Vec2{let rad=r[0].max(0.0).sqrt();let phi=TAU*r[1];[rad*phi.cos(),rad*phi.sin()]}
pub fn sample_cos_hemisphere(n:Vec3,r:Vec2)->(Vec3,f32){let d=sample_uniform_disk(r);let z=(1.0-d[0]*d[0]-d[1]*d[1]).max(0.0).sqrt();let(t,b)=orthonormals(n);(to_global([d[0],d[1],z],t,b,n),z/PI)}
pub fn sample_uniform_sphere(r:Vec2)->Vec3{let z=1.0-2.0*r[0];let phi=TAU*r[1];let s=(1.0-z*z).max(0.0).sqrt();[s*phi.cos(),s*phi.sin(),z]}
pub fn sample_uniform_cone(axis:Vec3,one_minus_cos:f32,r:Vec2)->(Vec3,f32,f32){
 let cos_t=1.0-r[0]*one_minus_cos;let sin_t=(1.0-cos_t*cos_t).max(0.0).sqrt();let phi=TAU*r[1];
 let(t,b)=orthonormals(axis);let d=to_global([sin_t*phi.cos(),sin_t*phi.sin(),cos_t],t,b,axis);
 let pdf=if one_minus_cos>0.0{1.0/(TAU*one_minus_cos)}else{0.0};(d,cos_t,pdf)}
pub fn sin_sqr_to_one_minus_cos(s:f32)->f32{1.0-(1.0-s.clamp(0.0,1.0)).sqrt()}
pub fn pdf_cos_hemisphere(n:Vec3,d:Vec3)->f32{dot(n,d).max(0.0)/PI}
pub fn mis_weight(pdf_a:f32,pdf_b:f32)->f32{let a=pdf_a*pdf_a;let b=pdf_b*pdf_b;if a+b>0.0{a/(a+b)}else{0.0}}

pub const OBJECT_NONE:i32=-1;pub const SHADER_NONE:i32=-1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct VolumeStackEntry{pub object:i32,pub shader:i32}
pub const EMPTY_ENTRY:VolumeStackEntry=
    VolumeStackEntry{object:OBJECT_NONE,shader:SHADER_NONE};
/// Fixed-capacity stack with sentinel-terminated logical length, as in
/// the kernel (entries after the first SHADER_NONE are ignored).
#[derive(Clone,Debug)]
pub struct VolumeStack{pub entries:Vec<VolumeStackEntry>,pub capacity:usize}
impl VolumeStack{
    pub fn new(capacity:usize)->Self{
        Self{entries:vec![EMPTY_ENTRY;capacity.max(1)],capacity:capacity.max(1)}}
    pub fn len(&self)->usize{
        self.entries.iter().position(|e|e.shader==SHADER_NONE)
            .unwrap_or(self.capacity)}
    pub fn is_empty(&self)->bool{self.len()==0}
    pub fn read(&self,i:usize)->VolumeStackEntry{
        self.entries.get(i).copied().unwrap_or(EMPTY_ENTRY)}
    pub fn write(&mut self,i:usize,e:VolumeStackEntry){
        if i<self.capacity{self.entries[i]=e;}}
    /// Exit entry i: swap last live entry into its place, sentinel the tail.
    pub fn exit(&mut self,exit_i:usize){
        let n=self.len();if exit_i>=n{return;}
        let last=n-1;
        if exit_i!=last{let e=self.read(last);self.write(exit_i,e);}
        self.write(last,EMPTY_ENTRY);}
    /// Enter/exit on a surface hit. No volume flag: no-op. Backfacing:
    /// remove matching (object,shader). Front-facing: append unless
    /// already present or the stack limit (capacity-1) is reached.
    pub fn enter_exit(&mut self,object:i32,shader:i32,
                      has_volume:bool,backfacing:bool){
        if !has_volume{return;}
        let n=self.len();
        if backfacing{
            for i in 0..n{let e=self.read(i);
                if e.object==object&&e.shader==shader{self.exit(i);return;}}
        }else{
            for i in 0..n{let e=self.read(i);
                if e.object==object&&e.shader==shader{return;}}
            if n>=self.capacity-1{return;}
            self.write(n,VolumeStackEntry{object,shader});
            self.write(n+1,EMPTY_ENTRY);}}
    /// After the last bounce keep only the world volume (index 0) when a
    /// background volume shader exists, else clear entirely.
    pub fn clean(&mut self,has_world_volume:bool){
        if has_world_volume&&self.capacity>1{self.write(1,EMPTY_ENTRY);}
        else{self.write(0,EMPTY_ENTRY);}}}
pub const SD_HETEROGENEOUS_VOLUME:u32=1;
pub const SD_NEED_VOLUME_ATTRIBUTES:u32=2;
pub const SD_OBJECT_HAS_VOLUME_ATTRIBUTES:u32=4;
pub const SD_VOLUME_MIS:u32=8;pub const SD_VOLUME_EQUIANGULAR:u32=16;
/// Homogeneity of one entry: heterogeneous flag, or shader+object both
/// needing volume attributes (world object exempt), makes it heterogeneous.
pub fn volume_entry_is_homogeneous(shader_flag:u32,object_flag:u32,
                                   is_world:bool)->bool{
    if shader_flag&SD_HETEROGENEOUS_VOLUME!=0{return false;}
    if shader_flag&SD_NEED_VOLUME_ATTRIBUTES!=0{
        if is_world{return true;}
        if object_flag&SD_OBJECT_HAS_VOLUME_ATTRIBUTES!=0{return false;}}
    true}
pub fn volume_stack_is_homogeneous(stack:&VolumeStack,
    flags:&dyn Fn(VolumeStackEntry)->(u32,u32,bool))->bool{
    for i in 0..stack.len(){let(s,o,w)=flags(stack.read(i));
        if !volume_entry_is_homogeneous(s,o,w){return false;}}
    true}
/// Ray-marching step: minimum object step over heterogeneous entries,
/// FLT_MAX when all homogeneous.
pub fn volume_stack_step_size(stack:&VolumeStack,
    info:&dyn Fn(VolumeStackEntry)->(bool,f32))->f32{
    let mut step=f32::MAX;
    for i in 0..stack.len(){let(homog,obj_step)=info(stack.read(i));
        if !homog{step=step.min(obj_step);}}
    step}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum VolumeSampleMethod{None=0,Distance=1,Equiangular=2,Mis=3}
/// Combining distance-only and equiangular-only entries, or any MIS
/// entry, yields MIS (bit values verified: 0, 1<<0, 1<<1, both).
pub fn volume_stack_sample_method(shader_flags:&[u32])->VolumeSampleMethod{
    let mut method=VolumeSampleMethod::None;
    for&f in shader_flags{
        if f&SD_VOLUME_MIS!=0{return VolumeSampleMethod::Mis;}
        if f&SD_VOLUME_EQUIANGULAR!=0{
            if method==VolumeSampleMethod::Distance{
                return VolumeSampleMethod::Mis;}
            method=VolumeSampleMethod::Equiangular;
        }else{
            if method==VolumeSampleMethod::Equiangular{
                return VolumeSampleMethod::Mis;}
            method=VolumeSampleMethod::Distance;}}
    method}
#[cfg(test)]mod tests{use super::*;
 #[test]fn enter_exit(){let mut s=VolumeStack::new(8);
   s.enter_exit(1,10,true,false);s.enter_exit(2,20,true,false);
   s.enter_exit(1,10,true,false);assert_eq!(s.len(),2);
   s.enter_exit(1,10,true,true);assert_eq!(s.len(),1);
   assert_eq!(s.read(0).object,2);}
 #[test]fn limit_and_clean(){let mut s=VolumeStack::new(3);
   s.enter_exit(1,10,true,false);s.enter_exit(2,20,true,false);
   s.enter_exit(3,30,true,false);assert_eq!(s.len(),2);
   s.clean(true);assert_eq!(s.len(),1);s.clean(false);assert!(s.is_empty());}
 #[test]fn methods(){assert_eq!(volume_stack_sample_method(&[]),
     VolumeSampleMethod::None);
   assert_eq!(volume_stack_sample_method(&[0,SD_VOLUME_EQUIANGULAR]),
     VolumeSampleMethod::Mis);
   assert_eq!(VolumeSampleMethod::Mis as u32,3);}}
