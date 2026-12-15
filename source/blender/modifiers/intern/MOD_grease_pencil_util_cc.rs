//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_grease_pencil_util.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_grease_pencil_util.cc";
pub const ORIGINAL_LINES: u32 = 456;
pub const STATUS: &str = "written-partial: bezier resampling simplified to polyline subdivision; curve mapping piecewise-linear";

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

// Shared grease-pencil modifier influence helpers (no ModifierTypeInfo).
pub fn init_influence_data(has_custom_curve:bool)->Influence{
 if has_custom_curve{Influence::with_curve()}else{Influence::default()}}
pub fn copy_influence_data(src:&Influence)->Influence{src.clone()}
pub fn free_influence_data(infl:&mut Influence){infl.custom_curve=None;}
/// ID links walked: the filter material (user-counted upstream).
pub fn foreach_influence_id_link(infl:&Influence)->Vec<Option<i32>>{vec![infl.material]}
#[derive(Clone,Debug,Default,PartialEq)] pub struct LayerInfo{pub name:String,pub pass_index:i32,pub group:Option<String>,pub drawing:Option<usize>,pub start_frame:Option<i32>}
/// Layer mask: name (or layer-group when the group flag matches a group)
/// and layer-pass filters, each with its invert flag.
pub fn get_filtered_layer_mask(layers:&[LayerInfo],infl:&Influence)->Vec<usize>{
 let name_filter=if infl.layer_name.is_empty(){None}else{Some(infl.layer_name.as_str())};
 let pass_filter=if infl.flag&INFL_USE_LAYER_PASS_FILTER!=0{Some(infl.layer_pass)}else{None};
 if name_filter.is_none()&&pass_filter.is_none(){return (0..layers.len()).collect();}
 let group_exists=name_filter.map(|n|layers.iter().any(|l|l.group.as_deref()==Some(n))).unwrap_or(false);
 let use_group=group_exists&&(infl.flag&INFL_USE_LAYER_GROUP_FILTER!=0||true);
 let mut out=Vec::new();
 for (i,layer) in layers.iter().enumerate(){
  if let Some(name)=name_filter{
   let hit=if use_group&&group_exists{layer.group.as_deref()==Some(name)}else{layer.name==name};
   if hit==(infl.flag&INFL_INVERT_LAYER_FILTER!=0){continue;}}
  if let Some(pass)=pass_filter{
   let hit=layer.pass_index==pass;
   if hit==(infl.flag&INFL_INVERT_LAYER_PASS_FILTER!=0){continue;}}
  out.push(i);}
 out}
pub fn get_material_passes(material_pass_by_slot:&[i32])->Vec<i32>{material_pass_by_slot.to_vec()}
pub fn get_filtered_stroke_mask(d:&Drawing,infl:&Influence,material_passes:&[i32])->Vec<usize>{
 filtered_strokes(d,infl,material_passes)}
pub fn get_influence_vertex_weights(d:&Drawing,infl:&Influence)->Vec<f32>{influence_weights(d,infl)}
/// Unique drawings reachable from the masked layers at a frame.
pub fn get_drawings_for_write(layers:&[LayerInfo],mask:&[usize])->Vec<usize>{
 let mut out:Vec<usize>=Vec::new();
 for &i in mask{if let Some(dr)=layers[i].drawing{if !out.contains(&dr){out.push(dr);}}}
 out}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct LayerDrawingInfo{pub drawing:usize,pub layer_index:usize}
pub fn get_drawing_infos_by_layer(layers:&[LayerInfo],mask:&[usize])->Vec<LayerDrawingInfo>{
 let mut seen:Vec<usize>=Vec::new();let mut out=Vec::new();
 for &i in mask{if let Some(dr)=layers[i].drawing{if !seen.contains(&dr){seen.push(dr);
  out.push(LayerDrawingInfo{drawing:dr,layer_index:i});}}}
 out}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct FrameDrawingInfo{pub drawing:usize,pub start_frame_number:i32}
pub fn get_drawing_infos_by_frame(layers:&[LayerInfo],mask:&[usize])->Vec<FrameDrawingInfo>{
 let mut seen:Vec<usize>=Vec::new();let mut out=Vec::new();
 for &i in mask{if let (Some(dr),Some(start))=(layers[i].drawing,layers[i].start_frame){
  if !seen.contains(&dr){seen.push(dr);out.push(FrameDrawingInfo{drawing:dr,start_frame_number:start});}}}
 out}
pub const CURVE_TYPE_POLY:i32=0; pub const CURVE_TYPE_BEZIER:i32=1;
/// Upstream resamples bezier strokes to evaluated poly points; here each
/// bezier segment is subdivided at its midpoint (stand-in approximation).
pub fn ensure_no_bezier_curves(d:&mut Drawing,curve_types:&[i32]){
 for ci in 0..d.curves.len(){
  if curve_types.get(ci).copied().unwrap_or(CURVE_TYPE_POLY)!=CURVE_TYPE_BEZIER{continue;}
  let old=d.curves[ci].clone();if old.len()<2{continue;}
  let mut new_curve=Vec::new();
  for w in old.windows(2){
   new_curve.push(w[0]);
   let mid=vlerp(d.positions[w[0]],d.positions[w[1]],0.5);
   d.positions.push(mid);new_curve.push(d.positions.len()-1);}
  new_curve.push(old[old.len()-1]);d.curves[ci]=new_curve;}}
pub fn layer_filter_panel()->PanelPlan{panel("layer_filter","Layer",&["layer_name","use_layer_group_filter","invert_layer_filter","use_layer_pass_filter","layer_pass","invert_layer_pass_filter"])}
pub fn material_filter_panel()->PanelPlan{panel("material_filter","Material",&["material","invert_material_filter","use_material_pass_filter","material_pass","invert_material_pass_filter"])}
pub fn vertex_group_panel()->PanelPlan{panel("vertex_group","Vertex Group",&["vertex_group","invert_vertex_group"])}
pub fn custom_curve_panel()->PanelPlan{panel("custom_curve","Custom Curve",&["use_custom_curve","custom_curve"])}
#[cfg(test)] mod tests{use super::*;
 #[test] fn layer_name_filter(){let layers=vec![LayerInfo{name:"A".into(),..Default::default()},LayerInfo{name:"B".into(),..Default::default()}];
  let mut infl=Influence::default();infl.layer_name="B".into();
  assert_eq!(get_filtered_layer_mask(&layers,&infl),vec![1]);}
 #[test] fn weights_default_one(){let d=Drawing{positions:vec![[0.0;3],[1.0,0.0,0.0]],..Default::default()};
  assert_eq!(get_influence_vertex_weights(&d,&Influence::default()),vec![1.0,1.0]);}
 #[test] fn drawings_unique(){let layers=vec![LayerInfo{drawing:Some(3),..Default::default()},LayerInfo{drawing:Some(3),..Default::default()}];
  assert_eq!(get_drawings_for_write(&layers,&[0,1]),vec![3]);}}
