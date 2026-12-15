//! Rust port of upstream Blender file `intern/cycles/kernel/bake/bake.h` (Cycles integrator/kernel).
//! Self-contained: device/scene types are local stand-ins; logic follows the original in own words.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/bake/bake.h";
pub const ORIGINAL_LINES: u32 = 239;
pub const STATUS: &str = "written-partial: shader evaluation/setup are closures; equirectangular/RGBE/Sobol are local mirrors";

pub type Vec3=[f32;3];
pub fn sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn mul(a:Vec3,b:Vec3)->Vec3{[a[0]*b[0],a[1]*b[1],a[2]*b[2]]}
pub fn len(a:Vec3)->f32{(a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt()}
pub fn ensure_finite(a:Vec3)->Vec3{ a.map(|x|if x.is_finite(){x}else{0.0}) }
pub fn saturate3(a:Vec3)->Vec3{ a.map(|x|x.clamp(0.0,1.0)) }
pub fn reduce_max(a:Vec3)->f32{ a[0].max(a[1]).max(a[2]) }
pub const SHADER_NONE:i32=-1;
pub const PATH_RAY_EMISSION:u32=1<<0;
pub const PATH_RAY_IMPORTANCE_BAKE:u32=1<<1;
pub const PRNG_BAKE_VOLUME_DENSITY_EVAL:u32=0x15b4f88d;
#[derive(Clone,Copy,Debug,Default)]
pub struct KernelShaderEvalInput { pub object:i32, pub prim:i32, pub u:f32, pub v:f32 }
/// Equirectangular (u,v) to direction, matching camera projection convention.
pub fn equirectangular_to_direction(u:f32,v:f32)->Vec3{
    let phi=(u-0.5)*2.0*std::f32::consts::PI;
    let theta=(0.5-v)*std::f32::consts::PI;
    [theta.cos()*phi.sin(),theta.sin(),-theta.cos()*phi.cos()] }
/// RGB -> RGBE packed as float bits (shared exponent).
pub fn rgb_to_rgbe(c:Vec3)->f32{
    let m=reduce_max(c);
    if m<1e-32 { return 0.0; }
    let (mantissa,exp)=frexp(m);
    let scale=mantissa*256.0/m;
    let r=(c[0]*scale).min(255.0) as u32;
    let g=(c[1]*scale).min(255.0) as u32;
    let b=(c[2]*scale).min(255.0) as u32;
    let e=(exp+128) as u32;
    f32::from_bits(r|(g<<8)|(b<<16)|(e<<24)) }
fn frexp(x:f32)->(f32,i32){ if x==0.0{return (0.0,0);}
    let bits=x.to_bits(); let exp=((bits>>23)&0xff) as i32-126;
    (f32::from_bits((bits&0x807f_ffff)|(126<<23)),exp) }
/// Deterministic low-discrepancy-ish 3D sample for voxel probing
/// (stand-in for Sobol-Burley; same contract: index -> point in unit cube).
pub fn sobol_burley_sample_3d(index:u32,seed:u32)->Vec3{
    fn hash(mut x:u32)->f32{ x^=x>>16; x=x.wrapping_mul(0x7feb352d);
        x^=x>>15; x=x.wrapping_mul(0x846ca68b); x^=x>>16;
        (x>>8) as f32/16_777_216.0 }
    [hash(index^seed),hash(index.wrapping_add(0x9e3779b9)^seed),
     hash(index.wrapping_mul(0x85ebca6b)^seed)] }
#[derive(Clone,Copy,Debug,Default)]
pub struct ShaderData { pub p:Vec3, pub object:i32, pub prim:i32,
    pub cache_miss:bool, pub runtime_flag:u32 }
/// Displacement: evaluate, take delta from original position, transform to
/// object space, force finite, write xyz.
pub fn kernel_displace_evaluate<F,G>(input:&[KernelShaderEvalInput],output:&mut [f32],
        cache_miss:&mut bool,offset:usize,mut setup:F,mut eval:G)
    where F:FnMut(&KernelShaderEvalInput)->ShaderData,
          G:FnMut(&mut ShaderData)->Vec3 /* inverse-dir transform of delta */{
    let inp=input[offset]; let mut sd=setup(&inp);
    let p=sd.p; let displaced=eval(&mut sd);
    let mut d=sub(displaced,p);
    if sd.cache_miss { *cache_miss=true; }
    d=ensure_finite(d);
    output[offset*3]=d[0]; output[offset*3+1]=d[1]; output[offset*3+2]=d[2]; }
/// Background: equirectangular ray + differentials from resolution packed in
/// object/prim fields, evaluate emission, write RGB.
pub fn kernel_background_evaluate<F>(input:&[KernelShaderEvalInput],
        output:&mut [f32],cache_miss:&mut bool,offset:usize,mut eval:F)
    where F:FnMut(Vec3,f32,u32)->(Vec3,bool) /* dir, ray_dD, path_flag -> color, miss */{
    let inp=input[offset];
    let dir=equirectangular_to_direction(inp.u,inp.v);
    let du=1.0/inp.object.max(1) as f32; let dv=1.0/inp.prim.max(1) as f32;
    let d_du=equirectangular_to_direction(inp.u+du,inp.v);
    let d_dv=equirectangular_to_direction(inp.u,inp.v+dv);
    let ray_dd=0.5*(len(sub(d_du,dir))+len(sub(d_dv,dir)));
    let (color,miss)=eval(dir,ray_dd,PATH_RAY_EMISSION|PATH_RAY_IMPORTANCE_BAKE);
    if miss { *cache_miss=true; }
    let c=ensure_finite(color);
    output[offset*3]=c[0]; output[offset*3+1]=c[1]; output[offset*3+2]=c[2]; }
/// Curve shadow transparency baked to a single RGBE float.
pub fn kernel_curve_shadow_transparency_evaluate<F>(
        input:&[KernelShaderEvalInput],output:&mut [f32],cache_miss:&mut bool,
        offset:usize,mut eval:F)
    where F:FnMut(&KernelShaderEvalInput)->(Vec3,bool){
    let (transparency,miss)=eval(&input[offset]);
    if miss { *cache_miss=true; }
    output[offset]=rgb_to_rgbe(saturate3(transparency)); }
#[derive(Clone,Copy,Debug)]
pub struct Extrema { pub min:f32, pub max:f32 }
impl Extrema { pub fn new()->Self{ Self{min:f32::MAX,max:-f32::MAX} }
    pub fn merge(&mut self,v:f32){ self.min=self.min.min(v);
        self.max=self.max.max(v); } }
/// Volume density extrema over a voxel: 1 sample if homogeneous else 16,
/// scaled by object density. Input pairs: [position, shader/voxel-size].
pub fn kernel_volume_density_evaluate<F>(input:&[KernelShaderEvalInput],
        output:&mut [f32],cache_miss:&mut bool,offset:usize,homogeneous:bool,
        density_scale:f32,transform_applied:bool,mut eval:F)
    where F:FnMut(Vec3)->(Vec3,Vec3,bool) /* extinction, emission, miss */{
    if input[offset*2+1].object==SHADER_NONE { return; }
    let inp=input[offset*2];
    let base=[f32::from_bits(inp.prim as u32),inp.u,inp.v];
    let inp2=input[offset*2+1];
    let voxel=[f32::from_bits(inp2.prim as u32),inp2.u,inp2.v];
    let num_samples=if homogeneous{1}else{16};
    let mut extrema=Extrema::new();
    for sample in 0..num_samples {
        let rand=sobol_burley_sample_3d(
            (sample+offset as i32*num_samples) as u32,PRNG_BAKE_VOLUME_DENSITY_EVAL);
        let mut p=add(base,mul(rand,voxel));
        if !transform_applied { p=p; } // object transform applied by caller closure
        let (extinction,emission,miss)=eval(p);
        if miss { *cache_miss=true; }
        extrema.merge(reduce_max(extinction).max(reduce_max(emission)));
    }
    output[offset*2]=extrema.min/density_scale;
    output[offset*2+1]=extrema.max/density_scale; }
#[cfg(test)] mod tests { use super::*;
  #[test] fn equirect_center(){ let d=equirectangular_to_direction(0.5,0.5);
    assert!(d[2]<-0.99); }
  #[test] fn displace_delta(){ let inp=[KernelShaderEvalInput::default()];
    let mut out=[0.0;3]; let mut miss=false;
    kernel_displace_evaluate(&inp,&mut out,&mut miss,0,
      |_|ShaderData{p:[1.0,0.0,0.0],..Default::default()},
      |sd|{ sd.cache_miss=true; [1.5,0.0,0.0] });
    assert_eq!(out,[0.5,0.0,0.0]); assert!(miss); }
  #[test] fn volume_extrema(){ let inp=[
      KernelShaderEvalInput{object:0,prim:0.0f32.to_bits() as i32,u:0.0,v:0.0},
      KernelShaderEvalInput{object:1,prim:1.0f32.to_bits() as i32,u:1.0,v:1.0}];
    let mut out=[0.0;2]; let mut miss=false;
    kernel_volume_density_evaluate(&inp,&mut out,&mut miss,0,true,2.0,true,
      |_|([2.0,1.0,0.0],[0.0;3],false));
    assert_eq!(out,[1.0,1.0]); }
  #[test] fn rgbe_zero(){ assert_eq!(rgb_to_rgbe([0.0;3]),0.0); } }
