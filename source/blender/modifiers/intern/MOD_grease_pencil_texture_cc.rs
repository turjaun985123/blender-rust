//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_grease_pencil_texture.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_grease_pencil_texture.cc";
pub const ORIGINAL_LINES: u32 = 396;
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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"GreasePencilTexture",name:"TextureMapping",struct_name:"GreasePencilTextureModifierData",kind:ModifierKind::NonGeometrical,flags:FLAG_ACCEPTS_GREASE_PENCIL|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE|FLAG_SUPPORTS_MAPPING,icon:"ICON_MOD_UVPROJECT",properties:&["mode","fit_method","uv_offset","uv_scale","alignment_rotation","fill_offset","fill_rotation","fill_scale","layer_pass"],depends_on_time:false,has_deform:false,has_modify_mesh:false,has_panel:true};
// DNA: fit CONSTANT_LENGTH=1 (default), FIT_STROKE=0; mode STROKE=0,FILL=1,BOTH=2.
pub const FIT_STROKE:i16=0; pub const FIT_CONSTANT_LENGTH:i16=1;
pub const MODE_STROKE:i16=0; pub const MODE_FILL:i16=1; pub const MODE_STROKE_AND_FILL:i16=2;
#[derive(Clone,Copy,Debug,PartialEq)] pub struct FillTransform{pub translation:Vec2,pub rotation:f32,pub scale:Vec2}
impl Default for FillTransform{fn default()->Self{Self{translation:[0.0,0.0],rotation:0.0,scale:[1.0,1.0]}}}
#[derive(Clone,Debug)] pub struct GreasePencilTextureModifierData{pub influence:Influence,pub uv_offset:f32,pub uv_scale:f32,pub fill_rotation:f32,pub fill_offset:Vec2,pub fill_scale:f32,pub layer_pass:i32,pub fit_method:i16,pub mode:i16,pub alignment_rotation:f32}
impl Default for GreasePencilTextureModifierData{fn default()->Self{Self{influence:Influence::default(),uv_offset:0.0,uv_scale:1.0,fill_rotation:0.0,fill_offset:[0.0,0.0],fill_scale:1.0,layer_pass:0,fit_method:FIT_CONSTANT_LENGTH,mode:MODE_STROKE,alignment_rotation:0.0}}}
pub fn rotate2(p:Vec2,angle:f32)->Vec2{let(c,s)=(angle.cos(),angle.sin());[p[0]*c-p[1]*s,p[0]*s+p[1]*c]}
/// Legacy stroke-space axes: X from p0->p1, Y orthogonal in the stroke
/// plane using the point at 3/4 of the stroke (identity under 2 points).
pub fn legacy_stroke_axes(positions:&[Vec3])->(Vec3,Vec3){
 if positions.len()<2{return([1.0,0.0,0.0],[0.0,1.0,0.0]);}
 let p0=positions[0];let x=vnorm(vsub(positions[1],p0));
 let p3=positions[(positions.len() as f32*0.75) as usize];
 let local3=if positions.len()==2{vsub(vscale(p3,0.001),p0)}else{vsub(p3,p0)};
 let normal=vcross(x,local3);let y=vnorm(vcross(normal,x));(x,y)}
pub fn write_stroke_transforms(d:&mut Drawing,strokes:&[usize],offset:f32,rotation:f32,scale:f32,normalize_u:bool){
 if d.u_translation.len()<d.curves.len(){d.u_translation.resize(d.curves.len(),0.0);}
 if d.u_scale.len()<d.curves.len(){d.u_scale.resize(d.curves.len(),1.0);}
 if d.rotations.len()<d.positions.len(){d.rotations.resize(d.positions.len(),0.0);}
 for &ci in strokes{
  let curve=d.curves[ci].clone();let cyclic=d.cyclic.get(ci).copied().unwrap_or(false);
  let lengths=d.curve_lengths(&curve,cyclic);
  let norm=if normalize_u{safe_rcp(*lengths.last().unwrap_or(&0.0))}else{1.0};
  d.u_translation[ci]+=offset; d.u_scale[ci]*=scale*norm;
  for &p in &curve{d.rotations[p]+=rotation;}}}
/// Fill transform via the legacy GPv2 variables: translation is added in
/// legacy space, then rotation about (0.5,0.5) and scaling are reapplied.
pub fn write_fill_transforms(transforms:&mut[FillTransform],strokes:&[usize],offset:Vec2,rotation:f32,scale:f32){
 for &ci in strokes{ if ci>=transforms.len(){continue;}
  let t=transforms[ci];
  let legacy_t=rotate2([0.5*t.scale[0]*t.translation[0]-0.5,0.5*t.scale[1]*t.translation[1]-0.5],-t.rotation);
  let legacy_s=[0.5*t.scale[0],0.5*t.scale[1]];
  let new_t=[legacy_t[0]+offset[0],legacy_t[1]+offset[1]];
  let new_r=t.rotation+rotation; let new_s=[legacy_s[0]*scale,legacy_s[1]*scale];
  let rot=rotate2(new_t,new_r);
  transforms[ci]=FillTransform{translation:[(rot[0]+0.5)*safe_rcp(new_s[0]),(rot[1]+0.5)*safe_rcp(new_s[1])],rotation:new_r,scale:[2.0*new_s[0],2.0*new_s[1]]};}}
pub fn modify_curves(data:&GreasePencilTextureModifierData,d:&mut Drawing,fill:&mut[FillTransform],material_passes:&[i32]){
 let strokes=filtered_strokes(d,&data.influence,material_passes);
 let normalize_u=data.fit_method==FIT_STROKE;
 match data.mode{
  MODE_FILL=>write_fill_transforms(fill,&strokes,data.fill_offset,data.fill_rotation,data.fill_scale),
  MODE_STROKE_AND_FILL=>{write_stroke_transforms(d,&strokes,data.uv_offset,data.alignment_rotation,data.uv_scale,normalize_u);
   write_fill_transforms(fill,&strokes,data.fill_offset,data.fill_rotation,data.fill_scale);}
  _=>write_stroke_transforms(d,&strokes,data.uv_offset,data.alignment_rotation,data.uv_scale,normalize_u)}}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("texture","TextureMapping",&["mode","fit_method","uv_offset","uv_scale","alignment_rotation","fill_offset","fill_rotation","fill_scale"],vec![influence_panel()])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=GreasePencilTextureModifierData::default();assert_eq!(d.fit_method,1);assert_eq!(d.uv_scale,1.0);}
 #[test] fn stroke_fit_normalizes(){let mut dr=Drawing{positions:vec![[0.0;3],[2.0,0.0,0.0]],curves:vec![vec![0,1]],..Default::default()};
  let mut data=GreasePencilTextureModifierData::default();data.fit_method=FIT_STROKE;data.uv_offset=0.25;
  modify_curves(&data,&mut dr,&mut[],&[]);assert_eq!(dr.u_translation[0],0.25);assert_eq!(dr.u_scale[0],0.5);}}
