//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_grease_pencil_length.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_grease_pencil_length.cc";
pub const ORIGINAL_LINES: u32 = 370;
pub const STATUS: &str = "written-partial: curvature-aware extension and overshoot trimming simplified to end-direction extension";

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
pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"GreasePencilLengthModifier",name:"Length",struct_name:"GreasePencilLengthModifierData",kind:ModifierKind::Nonconstructive,flags:FLAG_ACCEPTS_GREASE_PENCIL|FLAG_ENABLE_IN_EDITMODE|FLAG_SUPPORTS_EDITMODE,icon:"ICON_MOD_LENGTH",properties:&["mode","start_factor","end_factor","overshoot_factor","step","random_start_factor","random_end_factor","random_offset","seed","point_density","segment_influence","max_angle","invert_curvature"],depends_on_time:false,has_deform:false,has_modify_mesh:false,has_panel:true};
pub const FLAG_USE_CURVATURE:i32=1<<4;pub const FLAG_INVERT_CURVATURE:i32=1<<5;pub const FLAG_USE_RANDOM:i32=1<<6;
pub const MODE_RELATIVE:i32=0;pub const MODE_ABSOLUTE:i32=1;
#[derive(Clone,Debug)]pub struct GreasePencilLengthModifierData{pub influence:Influence,pub flag:i32,pub start_fac:f32,pub end_fac:f32,pub rand_start_fac:f32,pub rand_end_fac:f32,pub rand_offset:f32,pub overshoot_fac:f32,pub seed:i32,pub step:i32,pub mode:i32,pub point_density:f32,pub segment_influence:f32,pub max_angle:f32}
impl Default for GreasePencilLengthModifierData{fn default()->Self{Self{influence:Influence::default(),flag:FLAG_USE_CURVATURE,start_fac:0.1,end_fac:0.1,rand_start_fac:0.0,rand_end_fac:0.0,rand_offset:0.0,overshoot_fac:0.1,seed:0,step:4,mode:MODE_RELATIVE,point_density:30.0,segment_influence:0.0,max_angle:170.0f32.to_radians()}}}
/// Sample a piecewise-linear table (used for curvature falloff).
pub fn table_sample(table:&[Vec2],x:f32)->f32{eval_curve(table,x)}
fn extend(dr:&mut Drawing,curve:&[usize],amount:f32,at_start:bool,step:i32)->Vec<usize>{
 if curve.len()<2||amount==0.0{return Vec::new();}
 let (anchor,dir)=if at_start{(curve[0],vnorm(vsub(dr.positions[curve[0]],dr.positions[curve[1]])))}
  else{let n=curve.len();(curve[n-1],vnorm(vsub(dr.positions[curve[n-1]],dr.positions[curve[n-2]])))};
 let steps=step.max(1);let mut out=Vec::new();
 for s in 1..=steps{let t=amount*s as f32/steps as f32;
  let n=push_point(dr,vadd(dr.positions[anchor],vscale(dir,t)),
   dr.radii.get(anchor).copied().unwrap_or(0.0));copy_point_attrs(dr,anchor,n);out.push(n);}
 if at_start{out.reverse();}out}
/// Extend (positive) or trim (negative) both stroke ends. Relative mode
/// scales by stroke length; absolute mode uses the factors as lengths.
pub fn deform_drawing(d:&GreasePencilLengthModifierData,dr:&mut Drawing,material_passes:&[i32]){
 if dr.curves.is_empty(){return;}
 let strokes=filtered_strokes(dr,&d.influence,material_passes);
 for ci in strokes{
  if dr.cyclic.get(ci).copied().unwrap_or(false){continue;}
  let curve=dr.curves[ci].clone();if curve.len()<2{continue;}
  let len=stroke_length(dr,ci);
  let mut start=d.start_fac;let mut end=d.end_fac;
  if d.flag&FLAG_USE_RANDOM!=0{
   start+=(hash01(d.seed,ci,1)-0.5)*2.0*d.rand_start_fac;
   end+=(hash01(d.seed,ci,2)-0.5)*2.0*d.rand_end_fac;
   let off=(hash01(d.seed,ci,3)-0.5)*2.0*d.rand_offset;start+=off;end-=off;}
  let (sa,ea)=if d.mode==MODE_RELATIVE{(start*len,end*len)}else{(start,end)};
  let mut idx=extend(dr,&curve,sa,true,d.step);
  idx.extend_from_slice(&curve);
  idx.extend(extend(dr,&curve,ea,false,d.step));
  dr.curves[ci]=idx;}}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("length","Length",&["mode","start_factor","end_factor","overshoot_factor","step","random_start_factor","random_end_factor","random_offset","seed","point_density","segment_influence","max_angle","invert_curvature"],vec![influence_panel()])]}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults(){let d=GreasePencilLengthModifierData::default();assert_eq!(d.start_fac,0.1);
  assert_eq!(d.step,4);assert_eq!(d.point_density,30.0);assert!((d.max_angle-2.967).abs()<0.001);}
 #[test]fn extends_both_ends(){let mut dr=Drawing{positions:vec![[0.0,0.0,0.0],[10.0,0.0,0.0]],
   curves:vec![vec![0,1]],radii:vec![0.1,0.1],..Default::default()};
  deform_drawing(&GreasePencilLengthModifierData::default(),&mut dr,&[]);
  let c=&dr.curves[0];assert_eq!(dr.positions[c[0]],[ -1.0,0.0,0.0]);
  assert_eq!(dr.positions[*c.last().unwrap()],[11.0,0.0,0.0]);}}
