//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_grease_pencil_weight_angle.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_grease_pencil_weight_angle.cc";
pub const ORIGINAL_LINES: u32 = 299;
pub const STATUS: &str = "written";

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
 pub u_translation:Vec<f32>,pub u_scale:Vec<f32>,pub rotations:Vec<f32>}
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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"GreasePencilWeightAngleModifier",name:"Weight Angle",struct_name:"GreasePencilWeightAngleModifierData",kind:ModifierKind::NonGeometrical,flags:FLAG_ACCEPTS_GREASE_PENCIL|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE|FLAG_SUPPORTS_MAPPING,icon:"ICON_MOD_VERTEX_WEIGHT",properties:&["target_vertex_group","use_invert_output","angle","axis","space","minimum_weight","use_multiply"],depends_on_time:false,has_deform:false,has_modify_mesh:false,has_panel:true};
pub const FLAG_MULTIPLY_DATA:i32=1<<5; pub const FLAG_INVERT_OUTPUT:i32=1<<6;
pub const SPACE_LOCAL:i16=0; pub const SPACE_WORLD:i16=1;
#[derive(Clone,Debug)] pub struct GreasePencilWeightAngleModifierData{pub influence:Influence,pub flag:i32,pub min_weight:f32,pub axis:i16,pub space:i16,pub angle:f32,pub target_vgname:String}
impl Default for GreasePencilWeightAngleModifierData{fn default()->Self{Self{influence:Influence::default(),flag:0,min_weight:0.0,axis:1,space:SPACE_LOCAL,angle:0.0,target_vgname:String::new()}}}
pub fn is_disabled(d:&GreasePencilWeightAngleModifierData)->bool{d.target_vgname.is_empty()}
pub fn target_vertex_group_available(name:&str,group_names:&[String])->bool{group_names.iter().any(|n|n==name)}
pub fn rotate_around_axis(v:Vec3,axis:Vec3,angle:f32)->Vec3{
 let a=vnorm(axis);let(c,s)=(angle.cos(),angle.sin());
 vadd(vadd(vscale(v,c),vscale(vcross(a,v),s)),vscale(a,vdot(a,v)*(1.0-c)))}
/// Signed angle from `reference` to `vec` around `axis`, in [-pi, pi].
pub fn angle_on_axis(reference:Vec3,vec:Vec3,axis:Vec3)->f32{
 let a=vnorm(axis);
 let r=vnorm(vsub(reference,vscale(a,vdot(reference,a))));
 let v=vnorm(vsub(vec,vscale(a,vdot(vec,a))));
 vdot(vcross(r,v),a).atan2(vdot(r,v))}
pub fn reference_vector(d:&GreasePencilWeightAngleModifierData,obmat:&Mat4)->(Vec3,Vec3){
 let mut axis=[0.0f32;3];axis[(d.axis.clamp(0,2)) as usize]=1.0;
 // Y axis subtracts 90 degrees because the reference starts at Z-up.
 let rot=d.angle-if d.axis==1{std::f32::consts::FRAC_PI_2}else{0.0};
 let mut vec_ref=rotate_around_axis([0.0,0.0,1.0],axis,rot);
 if d.space==SPACE_LOCAL{vec_ref=mat_dir(obmat,vec_ref);}
 (vec_ref,axis)}
pub fn write_weights(d:&GreasePencilWeightAngleModifierData,dr:&Drawing,material_passes:&[i32],obmat:&Mat4,dst:&mut[f32]){
 let strokes=filtered_strokes(dr,&d.influence,material_passes);
 let weights=influence_weights(dr,&d.influence);
 let(vec_ref,axis)=reference_vector(d,obmat);
 for ci in strokes{
  let curve=&dr.curves[ci];
  if curve.len()==1{if curve[0]<dst.len(){dst[curve[0]]=1.0;}continue;}
  for &point in curve.iter().skip(1){
   let influence=weights.get(point).copied().unwrap_or(0.0);
   if influence<=0.0||point>=dst.len(){continue;}
   let p1=mat_point(obmat,dr.positions[point]);
   let p2=mat_point(obmat,dr.positions[point-1]);
   let angle=angle_on_axis(vec_ref,vsub(p2,p1),axis);
   let mut weight=1.0-angle.sin();
   if d.flag&FLAG_INVERT_OUTPUT!=0{weight=1.0-weight;}
   dst[point]=if d.flag&FLAG_MULTIPLY_DATA!=0{dst[point]*weight}else{weight};
   dst[point]=(dst[point]*influence).clamp(d.min_weight,1.0);}
  if curve.len()>=2&&curve[0]<dst.len()&&curve[1]<dst.len(){dst[curve[0]]=dst[curve[1]];}}}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("weight_angle","Weight Angle",&["target_vertex_group","use_invert_output","angle","axis","space","minimum_weight","use_multiply"],vec![influence_panel()])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=GreasePencilWeightAngleModifierData::default();assert_eq!(d.axis,1);assert!(is_disabled(&d));}
 #[test] fn single_point_full(){let dr=Drawing{positions:vec![[0.0;3]],curves:vec![vec![0]],..Default::default()};
  let mut d=GreasePencilWeightAngleModifierData::default();d.target_vgname="g".into();
  let mut dst=vec![0.0];write_weights(&d,&dr,&[],&IDENTITY,&mut dst);assert_eq!(dst[0],1.0);}}
