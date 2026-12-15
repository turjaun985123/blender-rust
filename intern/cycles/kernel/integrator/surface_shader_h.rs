//! Surface closure preparation, BSDF eval/sample MIS, aggregate queries.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/integrator/surface_shader.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/integrator/surface_shader.h";
pub const ORIGINAL_LINES: u32 = 1304;
pub const STATUS: &str = "written-partial: SVM/OSL node evaluation, guiding distribution and closure allocators replaced by closure-list stand-in";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ClosureKind{None,Diffuse,Glossy,Transmission,Transparent,
    Translucent,Bssrdf,Emission,Background,Holdout,Glass,Hair,Volume}
impl ClosureKind{
    pub fn is_bsdf(self)->bool{matches!(self,Self::Diffuse|Self::Glossy|
        Self::Transmission|Self::Transparent|Self::Translucent|Self::Glass|Self::Hair)}
    pub fn is_bssrdf(self)->bool{self==Self::Bssrdf}
    pub fn is_bsdf_or_bssrdf(self)->bool{self.is_bsdf()||self.is_bssrdf()}}
#[derive(Clone,Copy,Debug)]
pub struct Closure{pub kind:ClosureKind,pub weight:Spectrum,pub n:Vec3,
    pub roughness:f32,pub sample_weight:f32}
impl Closure{pub fn new(kind:ClosureKind,weight:Spectrum)->Self{
    Self{kind,weight,n:[0.0,0.0,1.0],roughness:0.0,sample_weight:0.0}}}
#[derive(Clone,Debug,Default)]
pub struct ShaderData{pub closures:Vec<Closure>,pub n:Vec3,pub ng:Vec3,
    pub wi:Vec3,pub shader:i32,pub object:i32,pub prim:i32}
pub const FILTER_EMISSION:u32=1;pub const FILTER_DIFFUSE:u32=2;
pub const FILTER_GLOSSY:u32=4;pub const FILTER_TRANSMISSION:u32=8;
pub const FILTER_TRANSPARENT:u32=16;pub const FILTER_GLASS:u32=32;
/// Prepare closures: drop near-zero weights, compute sample weights from
/// weight luminance, apply bake/direct-light filters (transparent becomes
/// holdout under the transparent filter, as upstream).
pub fn surface_shader_prepare_closures(sd:&mut ShaderData,filter:u32){
    for c in sd.closures.iter_mut(){
        let lum=(c.weight[0]+c.weight[1]+c.weight[2])/3.0;
        c.sample_weight=lum.abs();
        let drop=(c.kind==ClosureKind::Diffuse&&filter&FILTER_DIFFUSE!=0)
            ||(c.kind==ClosureKind::Glossy&&filter&FILTER_GLOSSY!=0)
            ||(c.kind==ClosureKind::Transmission&&filter&FILTER_TRANSMISSION!=0)
            ||(c.kind==ClosureKind::Glass&&filter&FILTER_GLASS!=0)
            ||(c.kind==ClosureKind::Emission&&filter&FILTER_EMISSION!=0);
        if drop{c.kind=ClosureKind::None;c.sample_weight=0.0;}
        if c.kind==ClosureKind::Transparent&&filter&FILTER_TRANSPARENT!=0{
            c.kind=ClosureKind::Holdout;}}
    sd.closures.retain(|c|c.kind!=ClosureKind::None);}
/// Sample-weight-squared average roughness over BSDF/BSSRDF closures.
pub fn average_sample_weight_squared_roughness(sd:&ShaderData)->f32{
    let(mut num,mut den)=(0.0f32,0.0f32);
    for c in &sd.closures{if c.kind.is_bsdf_or_bssrdf(){
        num+=c.sample_weight*c.roughness*c.roughness;den+=c.sample_weight;}}
    if den>0.0{(num/den).sqrt()}else{0.0}}
pub fn average_roughness(sd:&ShaderData)->f32{
    let(mut num,mut den)=(0.0f32,0.0f32);
    for c in &sd.closures{if c.kind.is_bsdf_or_bssrdf(){
        num+=c.sample_weight*c.roughness;den+=c.sample_weight;}}
    if den>0.0{num/den}else{0.0}}
/// Per-closure lobe pdf stand-in: diffuse/translucent/bssrdf cosine,
/// glossy/glass roughness-concentrated, transmission cosine on far side.
pub fn closure_pdf(c:&Closure,wi:Vec3,wo:Vec3)->f32{
    let cos_o=dot(c.n,wo);let _=wi;
    match c.kind{
        ClosureKind::Diffuse|ClosureKind::Translucent|ClosureKind::Bssrdf=>
            cos_o.max(0.0)/PI,
        ClosureKind::Transmission=>((-cos_o).max(0.0))/PI,
        ClosureKind::Glossy|ClosureKind::Glass|ClosureKind::Hair=>{
            let a=c.roughness.max(1e-3);
            let h=normalize(add(wi,wo));let nh=dot(c.n,h).max(0.0);
            let d=a*a/((nh*nh*(a*a-1.0)+1.0).powi(2)*PI);
            d*nh/(4.0*dot(wi,h).abs().max(1e-6))},
        ClosureKind::Transparent=>if dot(wi,wo)>0.999{1.0}else{0.0},
        _=>0.0}}
pub fn closure_eval(c:&Closure,wi:Vec3,wo:Vec3)->Spectrum{
    let pdf=closure_pdf(c,wi,wo);
    if pdf<=0.0{return [0.0;3];}
    // Energy-shaped stand-in: weight * pdf-shaped lobe / pi for diffuse-like.
    match c.kind{
        ClosureKind::Diffuse|ClosureKind::Translucent=>
            scale(c.weight,1.0/PI),
        _=>scale(c.weight,pdf)}}
/// Exclusion by light-shader flags (diffuse/glossy/transmit/glass).
pub fn surface_shader_exclude(kind:ClosureKind,flags:u32)->bool{
    const EX_DIFFUSE:u32=1;const EX_GLOSSY:u32=2;const EX_TRANSMIT:u32=4;
    if flags&EX_DIFFUSE!=0&&kind==ClosureKind::Diffuse{return true;}
    if flags&EX_GLOSSY!=0&&kind==ClosureKind::Glossy{return true;}
    if flags&EX_TRANSMIT!=0&&kind==ClosureKind::Transmission{return true;}
    if flags&(EX_TRANSMIT|EX_GLOSSY)==(EX_TRANSMIT|EX_GLOSSY)
        &&kind==ClosureKind::Glass{return true;}
    false}
/// BSDF eval + summed pdf with MIS exclusion; returns (eval, pdf).
pub fn surface_shader_bsdf_eval(sd:&ShaderData,wi:Vec3,wo:Vec3,
    exclude_flags:u32,use_mis:bool)->(Spectrum,f32){
    let mut eval=[0.0;3];let mut pdf=0.0;let mut wsum=0.0;
    for c in &sd.closures{if !c.kind.is_bsdf_or_bssrdf(){continue;}
        if surface_shader_exclude(c.kind,exclude_flags){continue;}
        eval=add(eval,closure_eval(c,wi,wo));
        if use_mis{pdf+=c.sample_weight*closure_pdf(c,wi,wo);wsum+=c.sample_weight;}}
    if wsum>0.0{pdf/=wsum;}
    (eval,pdf)}
/// Pick a closure proportional to sample weight; returns index or None.
pub fn surface_shader_bsdf_sample_closure(sd:&ShaderData,rand:f32)
    ->Option<usize>{
    let total:f32=sd.closures.iter().filter(|c|c.kind.is_bsdf())
        .map(|c|c.sample_weight).sum();
    if total<=0.0{return None;}
    let mut acc=0.0;
    for(i,c)in sd.closures.iter().enumerate(){
        if !c.kind.is_bsdf(){continue;}
        acc+=c.sample_weight/total;
        if rand<acc{return Some(i);}}
    sd.closures.iter().rposition(|c|c.kind.is_bsdf())}
fn sum_kind(sd:&ShaderData,kinds:&[ClosureKind])->Spectrum{
    let mut e=[0.0;3];for c in &sd.closures{
        if kinds.contains(&c.kind){e=add(e,c.weight);}}e}
pub fn surface_shader_transparency(sd:&ShaderData)->Spectrum{
    sum_kind(sd,&[ClosureKind::Transparent])}
pub fn surface_shader_alpha(sd:&ShaderData)->Spectrum{
    sub([1.0;3],surface_shader_transparency(sd))}
pub fn surface_shader_diffuse(sd:&ShaderData)->Spectrum{
    sum_kind(sd,&[ClosureKind::Diffuse,ClosureKind::Bssrdf])}
pub fn surface_shader_glossy(sd:&ShaderData)->Spectrum{
    sum_kind(sd,&[ClosureKind::Glossy,ClosureKind::Glass])}
pub fn surface_shader_transmission(sd:&ShaderData)->Spectrum{
    sum_kind(sd,&[ClosureKind::Transmission])}
pub fn surface_shader_emission(sd:&ShaderData)->Spectrum{
    sum_kind(sd,&[ClosureKind::Emission])}
pub fn surface_shader_background(sd:&ShaderData)->Spectrum{
    sum_kind(sd,&[ClosureKind::Background])}
pub fn surface_shader_constant_emission(sd:&ShaderData)->bool{
    sd.closures.iter().any(|c|c.kind==ClosureKind::Emission)}
/// Weighted average normal over BSDF closures (AO/BSSRDF variants share it).
pub fn surface_shader_average_normal(sd:&ShaderData)->Vec3{
    let mut n=[0.0;3];for c in &sd.closures{
        if c.kind.is_bsdf_or_bssrdf(){n=add(n,scale(c.n,c.sample_weight));}}
    if length(n)>0.0{normalize(n)}else{sd.n}}
pub fn surface_shader_bssrdf_normal(sd:&ShaderData)->Vec3{
    let mut n=[0.0;3];for c in &sd.closures{
        if c.kind.is_bssrdf(){n=add(n,scale(c.n,c.sample_weight));}}
    if length(n)>0.0{normalize(n)}else{sd.n}}
/// Holdout weight; applying it zeroes other closures upstream.
pub fn surface_shader_apply_holdout(sd:&mut ShaderData)->Spectrum{
    let w=sum_kind(sd,&[ClosureKind::Holdout]);
    if length(w)>0.0{sd.closures.retain(|c|c.kind==ClosureKind::Holdout);}
    w}
/// Validate a BSDF sample direction against the geometric normal side.
pub fn validate_bsdf_sample(ng:Vec3,wi:Vec3,wo:Vec3,transmission:bool)->bool{
    let side_i=dot(ng,wi)>=0.0;let side_o=dot(ng,wo)>=0.0;
    if transmission{side_i!=side_o}else{side_i==side_o}}
#[cfg(test)]mod tests{use super::*;
 fn sd()->ShaderData{let mut s=ShaderData::default();s.n=[0.0,0.0,1.0];
   s.closures=vec![Closure::new(ClosureKind::Diffuse,[0.8;3]),
     Closure::new(ClosureKind::Emission,[2.0;3])];
   surface_shader_prepare_closures(&mut s,0);s}
 #[test]fn eval_pdf(){let(e,p)=surface_shader_bsdf_eval(&sd(),
   [0.0,0.0,1.0],[0.0,0.0,1.0],0,true);
   assert!(e[0]>0.0&&(p-1.0/PI).abs()<1e-5);}
 #[test]fn aggregates(){assert_eq!(surface_shader_emission(&sd()),[2.0;3]);
   assert_eq!(surface_shader_alpha(&sd()),[1.0;3]);}
 #[test]fn filter(){let mut s=sd();
   surface_shader_prepare_closures(&mut s,FILTER_DIFFUSE);
   assert_eq!(s.closures.len(),1);}}
