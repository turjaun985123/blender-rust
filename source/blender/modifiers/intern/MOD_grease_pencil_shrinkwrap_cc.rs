//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_grease_pencil_shrinkwrap.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_grease_pencil_shrinkwrap.cc";
pub const ORIGINAL_LINES: u32 = 358;
pub const STATUS: &str = "written-partial: BVH shrinkwrap cache and project/target-project modes simplified to nearest vertex/triangle search";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Vec4=[f32;4]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vdist(a:Vec3,b:Vec3)->f32{vlen(vsub(a,b))}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn safe_div(a:f32,b:f32)->f32{if b==0.0{0.0}else{a/b}}
pub fn safe_rcp(a:f32)->f32{if a==0.0{0.0}else{1.0/a}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0;3];}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}vnorm(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=self.face_normal(f);for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
 pub fn bounds(&self)->Option<(Vec3,Vec3)>{if self.positions.is_empty(){return None;}let mut lo=self.positions[0];let mut hi=lo;for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}Some((lo,hi))}
 pub fn neighbours(&self)->Vec<Vec<usize>>{let mut n=vec![Vec::new();self.positions.len()];for e in &self.edges{if e[0]<n.len()&&e[1]<n.len(){if !n[e[0]].contains(&e[1]){n[e[0]].push(e[1]);}if !n[e[1]].contains(&e[0]){n[e[1]].push(e[0]);}}}n}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{None,OnlyDeform,Constructive,Nonconstructive,NonGeometrical}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_USES_POINT_CACHE:u32=1<<5;
pub const FLAG_SINGLE:u32=1<<6; pub const FLAG_REQUIRES_ORIGINAL:u32=1<<7; pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
pub const FLAG_ACCEPTS_GREASE_PENCIL:u32=1<<11;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub kind:ModifierKind,pub flags:u32,pub icon:&'static str,pub properties:&'static[&'static str],pub depends_on_time:bool,pub has_deform:bool,pub has_modify_mesh:bool,pub has_panel:bool}
#[derive(Clone,Debug,PartialEq)] pub struct PanelPlan{pub id:&'static str,pub label:&'static str,pub properties:Vec<&'static str>,pub children:Vec<PanelPlan>}
pub fn panel(id:&'static str,label:&'static str,props:&[&'static str])->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:Vec::new()}}
pub fn panel_kids(id:&'static str,label:&'static str,props:&[&'static str],kids:Vec<PanelPlan>)->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:kids}}

// Grease-pencil stand-ins shared in shape (not code) with sibling GP modifiers.
pub const INFL_INVERT_LAYER_FILTER:i32=1<<0; pub const INFL_USE_LAYER_PASS_FILTER:i32=1<<1;
pub const INFL_INVERT_LAYER_PASS_FILTER:i32=1<<2; pub const INFL_INVERT_MATERIAL_FILTER:i32=1<<3;
pub const INFL_USE_MATERIAL_PASS_FILTER:i32=1<<4; pub const INFL_INVERT_MATERIAL_PASS_FILTER:i32=1<<5;
pub const INFL_INVERT_VERTEX_GROUP:i32=1<<6; pub const INFL_USE_CUSTOM_CURVE:i32=1<<7;
pub const INFL_USE_LAYER_GROUP_FILTER:i32=1<<8;
#[derive(Clone,Debug,PartialEq)]
pub struct Influence{pub flag:i32,pub layer_name:String,pub material:Option<i32>,pub layer_pass:i32,pub material_pass:i32,pub vertex_group_name:String,pub custom_curve:Option<Vec<Vec2>>}
impl Default for Influence{fn default()->Self{Self{flag:0,layer_name:String::new(),material:None,layer_pass:0,material_pass:0,vertex_group_name:String::new(),custom_curve:None}}}
impl Influence{pub fn with_curve()->Self{let mut s=Self::default();s.custom_curve=Some(vec![[0.0,0.0],[1.0,1.0]]);s}}
pub fn eval_curve(curve:&[Vec2],x:f32)->f32{
 if curve.is_empty(){return x;}
 if x<=curve[0][0]{return curve[0][1];}
 for w in curve.windows(2){if x<=w[1][0]{let t=safe_div(x-w[0][0],w[1][0]-w[0][0]);return w[0][1]+(w[1][1]-w[0][1])*t;}}
 curve[curve.len()-1][1]}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Drawing{pub positions:Vec<Vec3>,pub curves:Vec<Vec<usize>>,pub cyclic:Vec<bool>,pub radii:Vec<f32>,
 pub vertex_colors:Vec<Vec4>,pub fill_colors:Vec<Vec4>,pub opacities:Vec<f32>,pub material_index:Vec<i32>,
 pub is_fill_guide:Vec<bool>,pub vertex_groups:Vec<(String,Vec<f32>)>,
 pub u_translation:Vec<f32>,pub u_scale:Vec<f32>,pub rotations:Vec<f32>,pub strengths:Vec<f32>}
impl Drawing{
 pub fn curve_lengths(&self,curve:&[usize],cyclic:bool)->Vec<f32>{let mut out=Vec::new();let mut acc=0.0f32;
  for i in 0..curve.len(){if i>0{acc+=vdist(self.positions[curve[i]],self.positions[curve[i-1]]);}out.push(acc);}
  if cyclic&&curve.len()>1{acc+=vdist(self.positions[curve[0]],self.positions[curve[curve.len()-1]]);out.push(acc);}out}
}
/// Stroke mask: fill guides always excluded; material / material-pass
/// filters honour their invert flags (upstream get_filtered_stroke_mask).
pub fn filtered_strokes(d:&Drawing,infl:&Influence,material_passes:&[i32])->Vec<usize>{
 let mut out=Vec::new();
 for i in 0..d.curves.len(){
  if d.is_fill_guide.get(i).copied().unwrap_or(false){continue;}
  let mat=d.material_index.get(i).copied().unwrap_or(0);
  if let Some(m)=infl.material{let hit=mat==m;if hit==(infl.flag&INFL_INVERT_MATERIAL_FILTER!=0){continue;}}
  if infl.flag&INFL_USE_MATERIAL_PASS_FILTER!=0{
   let pass=material_passes.get(mat as usize).copied().unwrap_or(0);
   let hit=pass==infl.material_pass;
   if hit==(infl.flag&INFL_INVERT_MATERIAL_PASS_FILTER!=0){continue;}}
  out.push(i);}
 out}
/// Per-point influence weights: 1.0 everywhere when no group is named,
/// group weights (0 fallback) otherwise, inverted on request.
pub fn influence_weights(d:&Drawing,infl:&Influence)->Vec<f32>{
 if infl.vertex_group_name.is_empty(){return vec![1.0;d.positions.len()];}
 let base:Vec<f32>=match d.vertex_groups.iter().find(|(n,_)|*n==infl.vertex_group_name){
  Some((_,w))=>(0..d.positions.len()).map(|i|w.get(i).copied().unwrap_or(0.0)).collect(),
  None=>vec![0.0;d.positions.len()]};
 if infl.flag&INFL_INVERT_VERTEX_GROUP!=0{base.iter().map(|w|1.0-w).collect()}else{base}}
pub fn influence_panel()->PanelPlan{panel("influence","Influence",&["layer_name","use_layer_group_filter","invert_layer_filter","use_layer_pass_filter","layer_pass","invert_layer_pass_filter","material","invert_material_filter","use_material_pass_filter","material_pass","invert_material_pass_filter","vertex_group","invert_vertex_group","use_custom_curve","custom_curve"])}


pub fn clampf(x:f32,lo:f32,hi:f32)->f32{x.max(lo).min(hi)}
pub fn hash01(seed:i32,i:usize,salt:u32)->f32{let mut h=(seed as u32).wrapping_mul(2654435761)^((i as u32).wrapping_mul(40503))^salt.wrapping_mul(668265263);h^=h>>13;h=h.wrapping_mul(1274126177);h^=h>>16;(h>>8) as f32/16777216.0}
pub fn push_point(d:&mut Drawing,pos:Vec3,radius:f32)->usize{d.positions.push(pos);d.radii.push(radius);d.vertex_colors.push([0.0,0.0,0.0,1.0]);d.fill_colors.push([0.0,0.0,0.0,1.0]);d.opacities.push(1.0);d.strengths.push(1.0);d.u_translation.push(0.0);d.u_scale.push(1.0);d.rotations.push(0.0);for(_,w)in d.vertex_groups.iter_mut(){w.push(0.0);}d.positions.len()-1}
pub fn copy_point_attrs(d:&mut Drawing,src:usize,dst:usize){
 if src<d.radii.len()&&dst<d.radii.len(){d.radii[dst]=d.radii[src];}
 if src<d.vertex_colors.len()&&dst<d.vertex_colors.len(){d.vertex_colors[dst]=d.vertex_colors[src];}
 if src<d.fill_colors.len()&&dst<d.fill_colors.len(){d.fill_colors[dst]=d.fill_colors[src];}
 if src<d.opacities.len()&&dst<d.opacities.len(){d.opacities[dst]=d.opacities[src];}
 if src<d.strengths.len()&&dst<d.strengths.len(){d.strengths[dst]=d.strengths[src];}}
pub fn clone_stroke(d:&mut Drawing,ci:usize,offset:Vec3,scale:f32,center:Vec3,mat:Option<i32>)->usize{
 let src=d.curves[ci].clone();let mut idx=Vec::new();
 for &p in &src{let pos=vadd(center,vadd(vscale(vsub(d.positions[p],center),scale),offset));
  let r=d.radii.get(p).copied().unwrap_or(0.0)*scale.abs();let n=push_point(d,pos,r);copy_point_attrs(d,p,n);idx.push(n);}
 d.curves.push(idx);d.cyclic.push(d.cyclic.get(ci).copied().unwrap_or(false));
 d.material_index.push(mat.unwrap_or_else(||d.material_index.get(ci).copied().unwrap_or(0)));
 d.is_fill_guide.push(false);d.curves.len()-1}
pub fn retain_curves(d:&mut Drawing,keep:&[bool]){
 let mut c=Vec::new();let mut cy=Vec::new();let mut m=Vec::new();let mut f=Vec::new();
 for i in 0..d.curves.len(){if keep.get(i).copied().unwrap_or(false){c.push(d.curves[i].clone());
  cy.push(d.cyclic.get(i).copied().unwrap_or(false));m.push(d.material_index.get(i).copied().unwrap_or(0));
  f.push(d.is_fill_guide.get(i).copied().unwrap_or(false));}}
 d.curves=c;d.cyclic=cy;d.material_index=m;d.is_fill_guide=f;}
pub fn stroke_center(d:&Drawing,ci:usize)->Vec3{let c=&d.curves[ci];if c.is_empty(){return[0.0;3];}
 let mut s=[0.0f32;3];for &p in c{s=vadd(s,d.positions[p]);}vscale(s,1.0/c.len() as f32)}
pub fn stroke_length(d:&Drawing,ci:usize)->f32{let c=&d.curves[ci];let mut l=0.0;
 for i in 1..c.len(){l+=vdist(d.positions[c[i]],d.positions[c[i-1]]);}
 if d.cyclic.get(ci).copied().unwrap_or(false)&&c.len()>1{l+=vdist(d.positions[c[0]],d.positions[c[c.len()-1]]);}l}
pub fn rotate_euler(p:Vec3,rot:Vec3,center:Vec3)->Vec3{let mut q=vsub(p,center);
 let (sx,cx)=(rot[0].sin(),rot[0].cos());q=[q[0],cx*q[1]-sx*q[2],sx*q[1]+cx*q[2]];
 let (sy,cy)=(rot[1].sin(),rot[1].cos());q=[cy*q[0]+sy*q[2],q[1],-sy*q[0]+cy*q[2]];
 let (sz,cz)=(rot[2].sin(),rot[2].cos());q=[cz*q[0]-sz*q[1],sz*q[0]+cz*q[1],q[2]];vadd(center,q)}
pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"GreasePencilShrinkwrap",name:"Shrinkwrap",struct_name:"GreasePencilShrinkwrapModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_GREASE_PENCIL|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE|FLAG_SUPPORTS_MAPPING,icon:"ICON_MOD_SHRINKWRAP",properties:&["wrap_method","wrap_mode","project_limit","subsurf_levels","target","auxiliary_target","offset","smooth_factor","smooth_step"],depends_on_time:false,has_deform:false,has_modify_mesh:false,has_panel:true};
pub const TYPE_NEAREST_SURFACE:i16=0;pub const TYPE_PROJECT:i16=1;pub const TYPE_NEAREST_VERTEX:i16=2;pub const TYPE_TARGET_PROJECT:i16=3;
pub const MODE_ON_SURFACE:i8=0;pub const MODE_INSIDE:i8=1;pub const MODE_OUTSIDE:i8=2;pub const MODE_OUTSIDE_SURFACE:i8=3;pub const MODE_ABOVE_SURFACE:i8=4;
pub const OPT_ALLOW_POS_DIR:i8=1<<0;pub const OPT_ALLOW_NEG_DIR:i8=1<<1;
#[derive(Clone,Debug)]pub struct GreasePencilShrinkwrapModifierData{pub influence:Influence,pub target:Option<String>,pub target_is_mesh:bool,pub aux_target:Option<String>,pub aux_is_mesh:bool,pub keep_dist:f32,pub shrink_type:i16,pub shrink_opts:i8,pub shrink_mode:i8,pub proj_limit:f32,pub proj_axis:i8,pub subsurf_levels:i8,pub smooth_factor:f32,pub smooth_step:i32}
impl Default for GreasePencilShrinkwrapModifierData{fn default()->Self{Self{influence:Influence::default(),target:None,target_is_mesh:false,aux_target:None,aux_is_mesh:false,keep_dist:0.05,shrink_type:TYPE_NEAREST_SURFACE,shrink_opts:OPT_ALLOW_POS_DIR,shrink_mode:MODE_ON_SURFACE,proj_limit:0.0,proj_axis:0,subsurf_levels:0,smooth_factor:0.05,smooth_step:1}}}
pub fn is_disabled(d:&GreasePencilShrinkwrapModifierData)->bool{
 d.target.is_none()||!d.target_is_mesh||(d.aux_target.is_some()&&!d.aux_is_mesh)}
fn closest_on_triangle(p:Vec3,a:Vec3,b:Vec3,c:Vec3)->Vec3{
 // Barycentric clamp via edge/face candidate projection.
 let n=vnorm(vcross(vsub(b,a),vsub(c,a)));
 let proj=vsub(p,vscale(n,vdot(vsub(p,a),n)));
 let v0=vsub(b,a);let v1=vsub(c,a);let v2=vsub(proj,a);
 let d00=vdot(v0,v0);let d01=vdot(v0,v1);let d11=vdot(v1,v1);
 let d20=vdot(v2,v0);let d21=vdot(v2,v1);
 let denom=d00*d11-d01*d01;
 if denom.abs()>1e-12{let v=(d11*d20-d01*d21)/denom;let w=(d00*d21-d01*d20)/denom;
  if v>=0.0&&w>=0.0&&v+w<=1.0{return proj;}}
 let seg=|x:Vec3,y:Vec3|{let t=clampf(safe_div(vdot(vsub(p,x),vsub(y,x)),vdot(vsub(y,x),vsub(y,x))),0.0,1.0);vlerp(x,y,t)};
 let cands=[seg(a,b),seg(b,c),seg(c,a)];
 *cands.iter().min_by(|x,y|vdist(**x,p).partial_cmp(&vdist(**y,p)).unwrap()).unwrap()}
pub fn nearest_surface_point(target:&Mesh,p:Vec3,nearest_vertex:bool)->Option<Vec3>{
 if target.positions.is_empty(){return None;}
 if nearest_vertex||target.faces.is_empty(){
  return target.positions.iter().copied()
   .min_by(|a,b|vdist(*a,p).partial_cmp(&vdist(*b,p)).unwrap());}
 let mut best:Option<Vec3>=None;let mut best_d=f32::MAX;
 for f in &target.faces{for i in 1..f.len().saturating_sub(1){
  let q=closest_on_triangle(p,target.positions[f[0]],target.positions[f[i]],target.positions[f[i+1]]);
  let dist=vdist(q,p);if dist<best_d{best_d=dist;best=Some(q);}}}
 best}
/// Move points to the target surface plus keep_dist along the offset
/// direction, blended by influence, then smooth along each stroke.
pub fn modify_drawing(d:&GreasePencilShrinkwrapModifierData,dr:&mut Drawing,target:&Mesh,material_passes:&[i32]){
 if is_disabled(d)||dr.curves.is_empty(){return;}
 let strokes=filtered_strokes(dr,&d.influence,material_passes);
 let weights=influence_weights(dr,&d.influence);
 let nearest_vertex=d.shrink_type==TYPE_NEAREST_VERTEX;
 for ci in strokes{
  for &p in &dr.curves[ci].clone(){
   let w=weights.get(p).copied().unwrap_or(0.0);if w<=0.0{continue;}
   if let Some(q)=nearest_surface_point(target,dr.positions[p],nearest_vertex){
    let dir=vnorm(vsub(dr.positions[p],q));
    let dest=vadd(q,vscale(dir,d.keep_dist));
    dr.positions[p]=vlerp(dr.positions[p],dest,clampf(w,0.0,1.0));}}
  for _ in 0..d.smooth_step.max(0){
   let curve=dr.curves[ci].clone();let orig:Vec<Vec3>=curve.iter().map(|&p|dr.positions[p]).collect();
   for i in 1..curve.len().saturating_sub(1){
    let avg=vscale(vadd(orig[i-1],orig[i+1]),0.5);
    dr.positions[curve[i]]=vlerp(orig[i],avg,clampf(d.smooth_factor,0.0,1.0));}}}}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("shrinkwrap","Shrinkwrap",&["wrap_method","wrap_mode","target","auxiliary_target","offset","project_limit","subsurf_levels","smooth_factor","smooth_step"],vec![influence_panel()])]}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults(){let d=GreasePencilShrinkwrapModifierData::default();assert_eq!(d.keep_dist,0.05);
  assert_eq!(d.shrink_type,TYPE_NEAREST_SURFACE);assert_eq!(d.smooth_factor,0.05);assert!(is_disabled(&d));}
 #[test]fn snaps_to_plane(){let target=Mesh{positions:vec![[-1.0,-1.0,0.0],[1.0,-1.0,0.0],[1.0,1.0,0.0],[-1.0,1.0,0.0]],
   faces:vec![vec![0,1,2,3]],..Default::default()};
  let mut dr=Drawing{positions:vec![[0.0,0.0,1.0]],curves:vec![vec![0]],..Default::default()};
  let mut d=GreasePencilShrinkwrapModifierData::default();d.target=Some("mesh".into());
  d.target_is_mesh=true;d.keep_dist=0.0;d.smooth_step=0;
  modify_drawing(&d,&mut dr,&target,&[]);assert!(dr.positions[0][2].abs()<1e-6);}}
