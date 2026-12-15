//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_weightvgproximity.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_weightvgproximity.cc";
pub const ORIGINAL_LINES: u32 = 728;
pub const STATUS: &str = "written-partial: BVH acceleration substituted with exact brute-force closest-point search";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a); if l>1e-12{vscale(a,1.0/l)}else{[0.0,0.0,0.0]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{let w=m[0][3]*p[0]+m[1][3]*p[1]+m[2][3]*p[2]+m[3][3];let q=[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]];if w.abs()>1e-12{vscale(q,1.0/w)}else{q}}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn set_weight(&mut self,vert:usize,group:u32,w:f32){if self.deform.len()<=vert{self.deform.resize(vert+1,Vec::new());}let d=&mut self.deform[vert];if let Some(e)=d.iter_mut().find(|(i,_)|*i==group){e.1=w;}else{d.push((group,w));}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0,0.0,0.0];}let mut n=[0.0f32;3];for i in 0..f.len(){let a=self.positions[f[i]];let b=self.positions[f[(i+1)%f.len()]];n=vadd(n,vcross(a,b));}vnorm(n)}
 pub fn face_area(&self,f:&[usize])->f32{if f.len()<3{return 0.0;}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}0.5*vlen(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=vscale(self.face_normal(f),self.face_area(f));for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{OnlyDeform,Constructive,NonGeometrical}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_NO_USER_ADD:u32=1<<8;
pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub type_id:i32,pub kind:ModifierKind,pub flags:u32,pub properties:&'static[&'static str],pub depends_on_time:bool}

pub const ZEROFLOOR:f32=1.0e-32;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Falloff{None=0,Curve=1,Sharp=2,Smooth=3,Root=4,Sphere=7,Random=8,Step=9}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MaskTexChannel{Intensity=1,Red=2,Green=3,Blue=4,Hue=5,Saturation=6,Value=7,Alpha=8}
pub fn map_weight(fac:f32,falloff:Falloff,curve:&[(f32,f32)],random:f32)->f32{
 match falloff{Falloff::None=>fac,Falloff::Sharp=>fac*fac,
  Falloff::Smooth=>3.0*fac*fac-2.0*fac*fac*fac,Falloff::Root=>fac.max(0.0).sqrt(),
  Falloff::Sphere=>(2.0*fac-fac*fac).max(0.0).sqrt(),Falloff::Random=>random*fac,
  Falloff::Step=>if fac>=0.5{1.0}else{0.0},
  Falloff::Curve=>{if curve.is_empty(){fac}else if fac<=curve[0].0{curve[0].1}
   else{let mut r=curve[curve.len()-1].1;for w in curve.windows(2){
    if fac>=w[0].0&&fac<=w[1].0{let t=if (w[1].0-w[0].0).abs()>1e-9{(fac-w[0].0)/(w[1].0-w[0].0)}else{0.0};
     r=w[0].1+(w[1].1-w[0].1)*t;break;}}r}}}}
pub fn do_map(weights:&mut[f32],falloff:Falloff,invert:bool,curve:&[(f32,f32)],randoms:&[f32]){
 if !invert&&falloff==Falloff::None{return;}
 if !invert&&falloff==Falloff::Curve&&curve.is_empty(){return;}
 for (i,w) in weights.iter_mut().enumerate(){
  let r=randoms.get(i).copied().unwrap_or(0.5);
  let fac=map_weight(*w,falloff,curve,r);
  *w=if invert{1.0-fac}else{fac};}}
pub fn channel_value(channel:MaskTexChannel,rgba:[f32;4],intensity:f32)->f32{
 match channel{MaskTexChannel::Intensity=>intensity,MaskTexChannel::Red=>rgba[0],MaskTexChannel::Green=>rgba[1],
  MaskTexChannel::Blue=>rgba[2],MaskTexChannel::Alpha=>rgba[3],
  MaskTexChannel::Hue|MaskTexChannel::Saturation|MaskTexChannel::Value=>{
   let max=rgba[0].max(rgba[1]).max(rgba[2]);let min=rgba[0].min(rgba[1]).min(rgba[2]);let delta=max-min;
   match channel{MaskTexChannel::Value=>max,
    MaskTexChannel::Saturation=>if max>0.0{delta/max}else{0.0},
    _=>{if delta<=0.0{0.0}else{
     let h=if max==rgba[0]{((rgba[1]-rgba[2])/delta)%6.0}
      else if max==rgba[1]{(rgba[2]-rgba[0])/delta+2.0}
      else{(rgba[0]-rgba[1])/delta+4.0};
     (h/6.0).rem_euclid(1.0)}}}}}}
/// Blend org toward new by mask factors (constant * optional vgroup *
/// optional texture channel), mirroring weightvg_do_mask.
pub fn do_mask(org:&mut[f32],new:&[f32],fact:f32,mask_weights:Option<&[f32]>,invert_mask:bool,
 tex_values:Option<&[f32]>){
 if fact==0.0{return;}
 for i in 0..org.len().min(new.len()){
  let mut f=fact;
  if let Some(m)=mask_weights{let mut mw=m.get(i).copied().unwrap_or(0.0);
   if invert_mask{mw=1.0-mw;}f*=mw;}
  if let Some(t)=tex_values{f*=t.get(i).copied().unwrap_or(0.0);}
  org[i]=new[i]*f+org[i]*(1.0-f);}}
/// Write weights into a group, optionally adding/removing membership by
/// threshold and normalising all groups of each vertex to sum 1.
pub fn update_vg(mesh:&mut Mesh,group:u32,indices:Option<&[usize]>,weights:&[f32],
 do_add:bool,add_thresh:f32,do_rem:bool,rem_thresh:f32,normalize:bool){
 for (i,&w) in weights.iter().enumerate(){
  let v=indices.map(|ix|ix[i]).unwrap_or(i);
  if v>=mesh.positions.len(){continue;}
  let present=mesh.deform.get(v).map(|d|d.iter().any(|(g,_)|*g==group)).unwrap_or(false);
  if !present&&!(do_add&&w>add_thresh){continue;}
  if do_rem&&w<rem_thresh{
   if let Some(d)=mesh.deform.get_mut(v){d.retain(|(g,_)|*g!=group);}continue;}
  mesh.set_weight(v,group,w.clamp(0.0,1.0));
  if normalize{
   if let Some(d)=mesh.deform.get_mut(v){
    let sum:f32=d.iter().map(|(_,x)|*x).sum();
    if sum>ZEROFLOOR{for e in d.iter_mut(){e.1/=sum;}}}}}}

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"VertexWeightProximity",name:"Vertex Weight Proximity",struct_name:"WeightVGProximityModifierData",type_id:38,kind:ModifierKind::NonGeometrical,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_MAPPING|FLAG_SUPPORTS_EDITMODE,properties:&["vertex_group","target","proximity_mode","proximity_geometry","min_dist","max_dist","falloff_type","curve","normalize","mask_constant","mask_vertex_group","mask_texture"],depends_on_time:true};
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ProximityMode{Object=1,Geometry=2}
pub const PROX_GEOM_VERTS:i32=1<<0;pub const PROX_GEOM_EDGES:i32=1<<1;pub const PROX_GEOM_FACES:i32=1<<2;
pub const PROX_INVERT_MASK:i32=1<<3;pub const PROX_INVERT_FALLOFF:i32=1<<4;pub const PROX_NORMALIZE:i32=1<<5;
#[derive(Clone,Debug)] pub struct WeightVgProximityModifierData{pub defgrp_name:String,pub curve:Vec<(f32,f32)>,
 pub proximity_mode:ProximityMode,pub proximity_flags:i32,pub proximity_ob_target:Option<String>,pub mask_constant:f32,
 pub mask_defgrp_name:String,pub mask_tex_use_channel:MaskTexChannel,pub mask_texture:Option<String>,
 pub min_dist:f32,pub max_dist:f32,pub falloff_type:Falloff}
impl Default for WeightVgProximityModifierData{fn default()->Self{Self{defgrp_name:String::new(),curve:Vec::new(),
 proximity_mode:ProximityMode::Object,proximity_flags:PROX_GEOM_VERTS,proximity_ob_target:None,mask_constant:1.0,
 mask_defgrp_name:String::new(),mask_tex_use_channel:MaskTexChannel::Intensity,mask_texture:None,
 min_dist:0.0,max_dist:1.0,falloff_type:Falloff::None}}}
pub fn distance_to_segment(p:Vec3,a:Vec3,b:Vec3)->f32{
 let ab=vsub(b,a);let t=if vdot(ab,ab)>1e-12{(vdot(vsub(p,a),ab)/vdot(ab,ab)).clamp(0.0,1.0)}else{0.0};
 vlen(vsub(p,vlerp(a,b,t)))}
pub fn distance_to_triangle(p:Vec3,a:Vec3,b:Vec3,c:Vec3)->f32{
 // Closest point via barycentric projection clamped to the triangle.
 let ab=vsub(b,a);let ac=vsub(c,a);let ap=vsub(p,a);
 let d00=vdot(ab,ab);let d01=vdot(ab,ac);let d11=vdot(ac,ac);
 let d20=vdot(ap,ab);let d21=vdot(ap,ac);
 let denom=d00*d11-d01*d01;
 let (mut v,mut w)=if denom.abs()>1e-12{((d11*d20-d01*d21)/denom,(d00*d21-d01*d20)/denom)}else{(0.0,0.0)};
 v=v.clamp(0.0,1.0);w=w.clamp(0.0,1.0);
 if v+w>1.0{let s=v+w;v/=s;w/=s;}
 vlen(vsub(p,vadd(a,vadd(vscale(ab,v),vscale(ac,w)))))}
#[derive(Clone,Copy,Debug,Default)] pub struct Vert2GeomData{pub distance:f32,pub closest:Vec3}
pub fn get_vert2geom_distance(p:Vec3,target:&Mesh,flags:i32)->f32{
 let mut best=f32::INFINITY;
 if flags&PROX_GEOM_VERTS!=0{for q in &target.positions{best=best.min(vlen(vsub(p,*q)));}}
 if flags&PROX_GEOM_EDGES!=0{for e in &target.edges{
  best=best.min(distance_to_segment(p,target.positions[e[0]],target.positions[e[1]]));}}
 if flags&PROX_GEOM_FACES!=0{for f in &target.faces{
  for t in 1..f.len().saturating_sub(1){
   best=best.min(distance_to_triangle(p,target.positions[f[0]],target.positions[f[t]],target.positions[f[t+1]]));}}}
 if best.is_finite(){best}else{0.0}}
pub fn get_vert2ob_distance(p:Vec3,target_origin:Vec3)->f32{vlen(vsub(p,target_origin))}
pub fn do_map_proximity(d:&WeightVgProximityModifierData,distances:&[f32],randoms:&[f32])->Vec<f32>{
 let range=(d.max_dist-d.min_dist).abs().max(ZEROFLOOR);
 let mut weights:Vec<f32>=distances.iter().map(|dist|
  (1.0-((dist-d.min_dist)/range)).clamp(0.0,1.0)).collect();
 do_map(&mut weights,d.falloff_type,d.proximity_flags&PROX_INVERT_FALLOFF!=0,&d.curve,randoms);
 weights}
pub fn is_disabled(d:&WeightVgProximityModifierData)->bool{
 d.defgrp_name.is_empty()||d.proximity_ob_target.is_none()}
pub fn modify_mesh<F:Fn(usize)->Option<f32>>(d:&WeightVgProximityModifierData,mesh:&Mesh,
 target:&Mesh,target_origin:Vec3,tex_value:F,randoms:&[f32])->Mesh{
 let mut out=mesh.clone();
 let group=match mesh.group_index(&d.defgrp_name){Some(g)=>g,None=>return out};
 let distances:Vec<f32>=mesh.positions.iter().map(|p|match d.proximity_mode{
  ProximityMode::Object=>get_vert2ob_distance(*p,target_origin),
  ProximityMode::Geometry=>get_vert2geom_distance(*p,target,d.proximity_flags)}).collect();
 let new=do_map_proximity(d,&distances,randoms);
 let org:Vec<f32>=(0..mesh.positions.len()).map(|v|mesh.weight(v,Some(group))).collect();
 let mask_group=mesh.group_index(&d.mask_defgrp_name);
 let mask:Option<Vec<f32>>=mask_group.map(|g|(0..mesh.positions.len()).map(|v|mesh.weight(v,Some(g))).collect());
 let tex:Option<Vec<f32>>=if d.mask_texture.is_some(){
  Some((0..mesh.positions.len()).map(|v|tex_value(v).unwrap_or(0.0)).collect())}else{None};
 let mut result=org;
 do_mask(&mut result,&new,d.mask_constant,mask.as_deref(),d.proximity_flags&PROX_INVERT_MASK!=0,tex.as_deref());
 update_vg(&mut out,group,None,&result,true,0.0,false,0.0,d.proximity_flags&PROX_NORMALIZE!=0);
 out}
#[cfg(test)] mod tests{use super::*;
#[test] fn near_gets_weight(){let m=Mesh{positions:vec![[0.,0.,0.],[10.,0.,0.]],vertex_group_names:vec!["g".into()],..Default::default()};
 let mut d=WeightVgProximityModifierData::default();d.defgrp_name="g".into();d.proximity_ob_target=Some("t".into());
 let o=modify_mesh(&d,&m,&Mesh::default(),[0.,0.,0.],|_|None,&[]);
 assert_eq!(o.weight(0,Some(0)),1.0);assert_eq!(o.weight(1,Some(0)),0.0);}}

