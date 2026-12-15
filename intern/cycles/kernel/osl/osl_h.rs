//! ShaderData to ShaderGlobals conversion and closure-tree flattening.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/osl/osl.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/osl/osl.h";
pub const ORIGINAL_LINES: u32 = 291;
pub const STATUS: &str = "written-partial: OSL shader execution and closure-tree memory walk replaced by tree stand-in; flattening kept";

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

#[derive(Clone,Copy,Debug,Default)]
pub struct ShaderDataStandIn{pub p:Vec3,pub n:Vec3,pub ng:Vec3,
    pub wi:Vec3,pub u:f32,pub v:f32,pub time:f32,pub object:i32,
    pub prim:i32,pub shader:i32,pub backfacing:bool}
#[derive(Clone,Copy,Debug,Default)]
pub struct ShaderGlobals{pub p:Vec3,pub n:Vec3,pub ng:Vec3,pub i:Vec3,
    pub u:f32,pub v:f32,pub time:f32,pub raytype:u32,pub has_sd:bool}
pub fn shaderdata_to_shaderglobals(sd:&ShaderDataStandIn,
    visibility:u32,flag:u32)->ShaderGlobals{
    ShaderGlobals{p:sd.p,n:sd.n,ng:sd.ng,i:sd.wi,u:sd.u,v:sd.v,
        time:sd.time,raytype:visibility|(flag<<16),has_sd:true}}
#[derive(Clone,Debug,PartialEq)]
pub enum ClosureTree{
    Leaf{kind:&'static str,weight:Spectrum},
    Add(Box<ClosureTree>,Box<ClosureTree>),
    Mul(Spectrum,Box<ClosureTree>),
    Layer{top:Box<ClosureTree>,base:Box<ClosureTree>},
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FlatClosure{pub kind:&'static str,pub weight:Spectrum,
    pub layer_albedo:Vec3}
/// Flatten the closure tree: Add concatenates, Mul scales weights,
/// Layer attenuates the base by (1 - top albedo) and records layer
/// albedo, mirroring the upstream weight/albedo accumulation.
pub fn flatten_closure_tree(tree:&ClosureTree)->Vec<FlatClosure>{
    fn walk(tree:&ClosureTree,weight:Spectrum,albedo:Vec3,
            out:&mut Vec<FlatClosure>){
        match tree{
            ClosureTree::Leaf{kind,weight:w}=>{
                out.push(FlatClosure{kind,
                    weight:mul(weight,*w),layer_albedo:albedo});}
            ClosureTree::Add(a,b)=>{
                walk(a,weight,albedo,out);walk(b,weight,albedo,out);}
            ClosureTree::Mul(s,inner)=>{
                walk(inner,mul(weight,*s),albedo,out);}
            ClosureTree::Layer{top,base}=>{
                let top_flat=flatten_closure_tree(top);
                let mut top_albedo=[0.0;3];
                for f in &top_flat{top_albedo=add(top_albedo,f.weight);}
                walk(top,weight,albedo,out);
                let atten=sub([1.0;3],
                    [top_albedo[0].clamp(0.0,1.0),
                     top_albedo[1].clamp(0.0,1.0),
                     top_albedo[2].clamp(0.0,1.0)]);
                walk(base,mul(weight,atten),top_albedo,out);}}}
    let mut out=Vec::new();
    walk(tree,[1.0;3],[0.0;3],&mut out);out}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ShaderType{Surface,Volume,Displacement}
pub fn osl_eval_nodes(shader:ShaderType,weight:Spectrum)->Spectrum{
    let _=shader;weight}
#[cfg(test)]mod tests{use super::*;
 #[test]fn globals(){let sd=ShaderDataStandIn{p:[1.0,0.0,0.0],
     ..Default::default()};
   let g=shaderdata_to_shaderglobals(&sd,1,0);
   assert_eq!(g.p,[1.0,0.0,0.0]);assert!(g.has_sd);}
 #[test]fn flatten_add_mul(){let tree=ClosureTree::Mul([0.5;3],
     Box::new(ClosureTree::Add(
       Box::new(ClosureTree::Leaf{kind:"diffuse",weight:[1.0;3]}),
       Box::new(ClosureTree::Leaf{kind:"glossy",weight:[0.4;3]}))));
   let flat=flatten_closure_tree(&tree);
   assert_eq!(flat.len(),2);assert_eq!(flat[0].weight,[0.5;3]);}
 #[test]fn flatten_layer(){let tree=ClosureTree::Layer{
     top:Box::new(ClosureTree::Leaf{kind:"coat",weight:[0.25;3]}),
     base:Box::new(ClosureTree::Leaf{kind:"diffuse",weight:[1.0;3]})};
   let flat=flatten_closure_tree(&tree);
   assert_eq!(flat[1].weight,[0.75;3]);
   assert_eq!(flat[1].layer_albedo,[0.25;3]);}}
