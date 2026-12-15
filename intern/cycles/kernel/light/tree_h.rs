//! Light tree importance, cluster selection, sample and pdf.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/light/tree.h`; kernel logic over stand-ins,
//! constants checked against the original. No upstream text reproduced.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/light/tree.h";
pub const ORIGINAL_LINES: u32 = 952;
pub const STATUS: &str = "written-partial: kernel emitter/node arrays and orientation-cone data replaced by in-memory tree stand-in; importance/selection kept";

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
pub enum LightType{Point,Distant,Background,Area,Spot,Sun,Triangle}
#[derive(Clone,Copy,Debug)]
pub struct LightSample{pub p:Vec3,pub ng:Vec3,pub t:f32,pub d:Vec3,
    pub pdf:f32,pub pdf_selection:f32,pub eval_fac:f32,pub object:i32,
    pub prim:i32,pub shader:i32,pub group:i32,pub kind:LightType,
    pub emitter_id:i32}
impl Default for LightSample{fn default()->Self{Self{p:[0.0;3],
    ng:[0.0,0.0,1.0],t:f32::MAX,d:[0.0,0.0,1.0],pdf:0.0,pdf_selection:0.0,
    eval_fac:0.0,object:-1,prim:-1,shader:-1,group:0,
    kind:LightType::Point,emitter_id:-1}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct LightEval{pub eval_fac:f32,pub pdf:f32}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EmitterKind{Light,Mesh,Triangle}
#[derive(Clone,Copy,Debug)]
pub struct TreeEmitter{pub kind:EmitterKind,pub centroid:Vec3,
    pub normal:Vec3,pub energy:f32,pub cos_theta_u:f32,
    pub distance:Vec2,pub emitter_id:i32}
#[derive(Clone,Debug)]
pub struct TreeNode{pub left:Option<usize>,pub right:Option<usize>,
    pub emitter:Option<usize>,pub centroid:Vec3,pub energy:f32,
    pub cos_theta_u:f32,pub bbox_min:Vec3,pub bbox_max:Vec3}
impl TreeNode{
    pub fn is_leaf(&self)->bool{self.emitter.is_some()}}
pub fn is_light(e:&TreeEmitter)->bool{e.kind==EmitterKind::Light}
pub fn is_mesh(e:&TreeEmitter)->bool{e.kind==EmitterKind::Mesh}
pub fn is_triangle(e:&TreeEmitter)->bool{e.kind==EmitterKind::Triangle}
/// Cosine of subtended angle from bounding box: closest point distance
/// vs bbox diagonal radius.
pub fn light_tree_cos_bound_subtended_angle(bbox_min:Vec3,bbox_max:Vec3,
                                           p:Vec3)->f32{
    let closest=[p[0].clamp(bbox_min[0],bbox_max[0]),
                 p[1].clamp(bbox_min[1],bbox_max[1]),
                 p[2].clamp(bbox_min[2],bbox_max[2])];
    let d=length(sub(closest,p));
    let radius=0.5*length(sub(bbox_max,bbox_min));
    if d<=radius{return -1.0;}
    (1.0-(radius/d)*(radius/d)).max(0.0).sqrt()}
/// Importance: energy * orientation term / distance^2, with the
/// 1e-3 distance floor shape used to avoid singularities.
pub fn light_tree_importance(energy:f32,centroid:Vec3,normal:Vec3,
    cos_theta_u:f32,p:Vec3,n:Vec3)->f32{
    let to=sub(centroid,p);let d=length(to).max(1e-3);
    let dir=scale(to,1.0/d);
    let cos_receiver=dot(n,dir).max(0.0);
    let cos_emitter=dot(normal,neg(dir));
    // Orientation cone: full weight inside, fading to zero at the rim.
    let orient=if cos_emitter>=cos_theta_u{1.0}
        else{((cos_emitter-cos_theta_u)/(1.0-cos_theta_u).max(1e-6))
            .clamp(0.0,1.0)};
    energy*cos_receiver*orient/(d*d)}
pub fn emitter_importance(e:&TreeEmitter,p:Vec3,n:Vec3)->f32{
    light_tree_importance(e.energy,e.centroid,e.normal,e.cos_theta_u,p,n)}
pub fn node_importance(node:&TreeNode,p:Vec3,n:Vec3)->f32{
    light_tree_importance(node.energy,node.centroid,
        normalize(sub(p,node.centroid)),node.cos_theta_u,p,n)}
/// Left-child selection probability from child importances.
pub fn get_left_probability(left:f32,right:f32)->f32{
    let total=left+right;
    if total<=0.0{0.5}else{left/total}}
/// Reservoir sample update: replace with prob weight/total (1/count form
/// for equal weights is the special case upstream uses per cluster).
pub fn sample_reservoir(current:usize,candidate:usize,weight:f32,
    total:&mut f32,rand:f32)->usize{
    *total+=weight;
    if *total>0.0&&rand<weight/ *total{candidate}else{current}}
/// Descend the tree choosing children by importance; returns emitter
/// index and selection pdf (product of child probabilities).
pub fn light_tree_sample(nodes:&[TreeNode],emitters:&[TreeEmitter],
    root:usize,p:Vec3,n:Vec3,rand:f32)->Option<(usize,f32)>{
    if nodes.is_empty(){return None;}
    let mut idx=root;let mut pdf=1.0f32;let mut r=rand;
    loop{
        let node=&nodes[idx];
        if let Some(e)=node.emitter{
            let _=emitters;return Some((e,pdf));}
        let(left,right)=match(node.left,node.right){
            (Some(l),Some(r2))=>(l,r2),
            (Some(l),None)=>{idx=l;continue;}
            (None,Some(r2))=>{idx=r2;continue;}
            (None,None)=>return None};
        let li=node_importance(&nodes[left],p,n);
        let ri=node_importance(&nodes[right],p,n);
        let p_left=get_left_probability(li,ri);
        if r<p_left{pdf*=p_left;r=if p_left>0.0{r/p_left}else{r};idx=left;}
        else{pdf*=1.0-p_left;
            r=if p_left<1.0{(r-p_left)/(1.0-p_left)}else{r};idx=right;}
        if pdf==0.0{return None;}}}
/// Pdf of selecting a given emitter: product of child probabilities
/// along its path (found by search from root).
pub fn light_tree_pdf(nodes:&[TreeNode],root:usize,target_emitter:usize,
    p:Vec3,n:Vec3)->f32{
    fn walk(nodes:&[TreeNode],idx:usize,target:usize,p:Vec3,n:Vec3)
        ->Option<f32>{
        let node=&nodes[idx];
        if node.emitter==Some(target){return Some(1.0);}
        if node.is_leaf(){return None;}
        let mut result=None;
        if let Some(l)=node.left{
            if let Some(sub)=walk(nodes,l,target,p,n){
                let li=node_importance(&nodes[l],p,n);
                let ri=node.right.map_or(0.0,
                    |r|node_importance(&nodes[r],p,n));
                result=Some(get_left_probability(li,ri)*sub);}}
        if result.is_none(){
            if let Some(r)=node.right{
                if let Some(sub)=walk(nodes,r,target,p,n){
                    let li=node.left.map_or(0.0,
                        |l|node_importance(&nodes[l],p,n));
                    let ri=node_importance(&nodes[r],p,n);
                    result=Some((1.0-get_left_probability(li,ri))*sub);}}}
        result}
    walk(nodes,root,target_emitter,p,n).unwrap_or(0.0)}
pub fn light_tree_root_node_index(num_roots:usize,
                                  object_receiver:i32)->usize{
    if object_receiver<0||num_roots==0{0}
    else{(object_receiver as usize).min(num_roots-1)}}
/// Cluster select: pick among candidate emitters by importance reservoir.
pub fn light_tree_cluster_select_emitter(candidates:&[TreeEmitter],
    p:Vec3,n:Vec3,rand:f32)->Option<usize>{
    if candidates.is_empty(){return None;}
    let weights:Vec<f32>=candidates.iter()
        .map(|e|emitter_importance(e,p,n)).collect();
    let total:f32=weights.iter().sum();
    if total<=0.0{return Some(0);}
    let mut acc=0.0;
    for(i,w)in weights.iter().enumerate(){
        acc+=w/total;if rand<acc{return Some(i);}}
    Some(candidates.len()-1)}
pub fn compute_v(centroid:Vec3,p:Vec3)->Vec3{normalize(sub(centroid,p))}
#[cfg(test)]mod tests{use super::*;
 fn emitter(x:f32,energy:f32)->TreeEmitter{TreeEmitter{
   kind:EmitterKind::Light,centroid:[x,0.0,2.0],normal:[0.0,0.0,-1.0],
   energy,cos_theta_u:-1.0,distance:[1.0,3.0],emitter_id:0}}
 fn tree()->(Vec<TreeNode>,Vec<TreeEmitter>){
   let emitters=vec![emitter(-1.0,1.0),emitter(1.0,3.0)];
   let leaf=|e:usize,c:Vec3,en:f32|TreeNode{left:None,right:None,
     emitter:Some(e),centroid:c,energy:en,cos_theta_u:-1.0,
     bbox_min:c,bbox_max:c};
   let nodes=vec![TreeNode{left:Some(1),right:Some(2),emitter:None,
       centroid:[0.0,0.0,2.0],energy:4.0,cos_theta_u:-1.0,
       bbox_min:[-1.0,0.0,2.0],bbox_max:[1.0,0.0,2.0]},
     leaf(0,emitters[0].centroid,1.0),leaf(1,emitters[1].centroid,3.0)];
   (nodes,emitters)}
 #[test]fn sample_pdf_consistent(){let(nodes,emitters)=tree();
   let p=[0.0;3];let n=[0.0,0.0,1.0];
   let(e,pdf)=light_tree_sample(&nodes,&emitters,0,p,n,0.9).unwrap();
   assert_eq!(e,1);
   assert!((light_tree_pdf(&nodes,0,1,p,n)-pdf).abs()<1e-5);}
 #[test]fn importance_falloff(){let near=emitter_importance(
     &emitter(0.0,1.0),[0.0;3],[0.0,0.0,1.0]);
   assert!(near>0.0);}
 #[test]fn cos_bound(){assert_eq!(light_tree_cos_bound_subtended_angle(
   [-1.0;3],[1.0;3],[0.0;3]),-1.0);}}
