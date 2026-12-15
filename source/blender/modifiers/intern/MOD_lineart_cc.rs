//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_lineart.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_lineart.cc";
pub const ORIGINAL_LINES: u32 = 956;
pub const STATUS: &str = "written-partial: occlusion/chaining/light-contour feature-line engine (lineart/) omitted; edge classification over stand-in mesh";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Lineart Modifier",name:"Lineart",struct_name:"GreasePencilLineartModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_GREASE_PENCIL,icon:"ICON_MOD_LINEART",properties:&["source_type","source_object","source_collection","target_layer","target_material","radius","opacity","crease_threshold"],depends_on_time:false,has_deform:false,has_modify_mesh:false,has_panel:true};
// eLineartEdgeFlag bits (DNA_lineart_types.h).
pub const EDGE_MARK:u16=1<<0; pub const EDGE_CONTOUR:u16=1<<1; pub const EDGE_CREASE:u16=1<<2;
pub const EDGE_MATERIAL:u16=1<<3; pub const EDGE_INTERSECTION:u16=1<<4; pub const EDGE_LOOSE:u16=1<<5;
pub const EDGE_LIGHT_CONTOUR:u16=1<<6; pub const EDGE_PROJECTED_SHADOW:u16=1<<8;
pub const EDGE_FLAG_ALL_TYPE:u16=0x01ff; pub const EDGE_FLAG_INIT_TYPE:u16=0x37;
pub const SOURCE_OBJECT:i32=0; pub const SOURCE_COLLECTION:i32=1; // LINEART_SOURCE_*
pub const CALC_ALLOW_DUPLI_OBJECTS:i32=1<<2; pub const CALC_ALLOW_CLIPPING_BOUNDARIES:i32=1<<4;
pub const CALC_MATCH_OUTPUT_VGROUP:i32=1<<8; pub const CALC_USE_CREASE_ON_SHARP_EDGES:i32=1<<16;
pub const CALC_FILTER_FACE_MARK_KEEP_CONTOUR:i32=1<<18; pub const CALC_USE_CUSTOM_CAMERA:i32=1<<17;
#[derive(Clone,Debug)] pub struct GreasePencilLineartModifierData{
 pub edge_types:u16,pub source_type:i32,pub use_multiple_levels:bool,pub level_start:i16,pub level_end:i16,
 pub source_camera:Option<String>,pub light_contour_object:Option<String>,
 pub source_object:Option<String>,pub source_collection:Option<String>,
 pub target_material:Option<String>,pub target_layer:String,
 pub source_vertex_group:String,pub vgname:String,
 pub overscan:f32,pub shadow_camera_fov:f32,pub shadow_camera_size:f32,pub shadow_camera_near:f32,pub shadow_camera_far:f32,
 pub opacity:f32,pub radius:f32,pub material_mask_bits:u8,pub intersection_mask:u8,
 pub shadow_selection:u8,pub silhouette_selection:u8,pub fill_strokes:u8,
 pub crease_threshold:f32,pub angle_splitting_threshold:f32,pub chain_smooth_tolerance:f32,
 pub chaining_image_threshold:f32,pub calculation_flags:i32,pub flags:i32,pub stroke_depth_offset:f32,
 pub use_cache:bool,pub is_baked:bool}
impl Default for GreasePencilLineartModifierData{fn default()->Self{Self{
 edge_types:EDGE_FLAG_INIT_TYPE,source_type:SOURCE_COLLECTION,use_multiple_levels:false,level_start:0,level_end:0,
 source_camera:None,light_contour_object:None,source_object:None,source_collection:None,
 target_material:None,target_layer:String::new(),source_vertex_group:String::new(),vgname:String::new(),
 overscan:0.1,shadow_camera_fov:0.0,shadow_camera_size:200.0,shadow_camera_near:0.1,shadow_camera_far:200.0,
 opacity:1.0,radius:0.0025,material_mask_bits:0,intersection_mask:0,shadow_selection:0,silhouette_selection:0,fill_strokes:0,
 crease_threshold:2.443_460_9, // DEG2RAD(140)
 angle_splitting_threshold:0.0,chain_smooth_tolerance:0.0,chaining_image_threshold:0.001,
 calculation_flags:CALC_ALLOW_DUPLI_OBJECTS|CALC_ALLOW_CLIPPING_BOUNDARIES|CALC_USE_CREASE_ON_SHARP_EDGES|CALC_FILTER_FACE_MARK_KEEP_CONTOUR|CALC_MATCH_OUTPUT_VGROUP,
 flags:0,stroke_depth_offset:0.05,use_cache:false,is_baked:false}}}
pub fn is_disabled(d:&GreasePencilLineartModifierData)->bool{
 if d.target_layer.is_empty()||d.target_material.is_none(){return true;}
 if d.source_type==SOURCE_OBJECT&&d.source_object.is_none(){return true;}
 if d.source_type==SOURCE_COLLECTION&&d.source_collection.is_none(){return true;}
 d.is_baked}
pub fn is_first_lineart(stack_is_lineart:&[bool],index:usize)->bool{
 stack_is_lineart.get(index).copied().unwrap_or(false)&&!stack_is_lineart[..index].iter().any(|&b|b)}
pub fn is_last_lineart(stack:&[(bool,bool)],index:usize,use_render:bool)->bool{
 // (is_lineart, enabled_for_mode) pairs; render flag pre-selected by caller.
 if !stack.get(index).map(|s|s.0).unwrap_or(false){return false;}
 let _=use_render;
 !stack[index+1..].iter().any(|&(is_la,enabled)|is_la&&enabled)}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct StrokeSegment{pub a:Vec3,pub b:Vec3,pub edge_type:u16,pub level:i16,pub radius:f32,pub opacity:f32}
/// Classify mesh edges into enabled feature types. Contour = boundary or
/// front/back-facing pair seen from `view_dir`; crease = dihedral angle
/// beyond the threshold; material = differing face materials; loose =
/// edgeless-face edge. Occlusion levels are not computed (level 0).
pub fn generate_strokes(d:&GreasePencilLineartModifierData,mesh:&Mesh,view_dir:Vec3,edge_marks:&[bool])->Vec<StrokeSegment>{
 if is_disabled(d){return Vec::new();}
 let level_end=if d.use_multiple_levels{d.level_end}else{d.level_start};
 if d.level_start>level_end||d.level_start>0{return Vec::new();}
 let mut edge_faces:Vec<Vec<usize>>=vec![Vec::new();mesh.edges.len()];
 for (fi,f) in mesh.faces.iter().enumerate(){
  for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];
   if let Some(ei)=mesh.edges.iter().position(|e|(e[0]==a&&e[1]==b)||(e[0]==b&&e[1]==a)){
    edge_faces[ei].push(fi);}}}
 let mut out=Vec::new();
 for (ei,e) in mesh.edges.iter().enumerate(){
  let faces=&edge_faces[ei];let mut kind=0u16;
  if edge_marks.get(ei).copied().unwrap_or(false){kind|=EDGE_MARK;}
  if faces.is_empty(){kind|=EDGE_LOOSE;}
  else if faces.len()==1{kind|=EDGE_CONTOUR;}
  else{
   let n0=mesh.face_normal(&mesh.faces[faces[0]]);
   let n1=mesh.face_normal(&mesh.faces[faces[1]]);
   if vdot(n0,view_dir)*vdot(n1,view_dir)<0.0{kind|=EDGE_CONTOUR;}
   let angle=vdot(n0,n1).clamp(-1.0,1.0).acos();
   if std::f32::consts::PI-angle>=std::f32::consts::PI-d.crease_threshold&&angle>0.01{kind|=EDGE_CREASE;}
   let m0=mesh.face_materials.get(faces[0]).copied().unwrap_or(0);
   let m1=mesh.face_materials.get(faces[1]).copied().unwrap_or(0);
   if m0!=m1{kind|=EDGE_MATERIAL;}}
  let enabled=kind&d.edge_types;
  if enabled!=0{out.push(StrokeSegment{a:mesh.positions[e[0]],b:mesh.positions[e[1]],
   edge_type:enabled,level:0,radius:d.radius,opacity:d.opacity});}}
 out}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("lineart","Lineart",
 &["use_cache","source_type","source_object","source_collection","use_invert_collection","target_layer","target_material","radius","opacity","fill_strokes"],
 vec![panel("edge_types","Edge Types",&["use_contour","silhouette_filtering","use_invert_silhouette","use_crease","crease_threshold","use_intersection","use_material","use_edge_mark","use_loose","use_light_contour"]),
  panel("options","Options",&["use_custom_camera","source_camera","use_object_instances","use_clip_plane_boundaries","use_crease_on_smooth","use_crease_on_sharp","overscan"]),
  panel("occlusion","Occlusion",&["use_multiple_levels","level_start","level_end"]),
  panel("material_mask","Material Mask",&["use_material_mask","material_mask_bits","use_material_mask_match"]),
  panel("intersection","Intersection",&["intersection_mask","use_intersection_match"]),
  panel("face_mark","Face Mark Filtering",&["use_face_mark","use_face_mark_invert","use_face_mark_boundaries","use_face_mark_keep_contour"]),
  panel("chaining","Chaining",&["use_fuzzy_intersections","use_fuzzy_all","use_loose_edge_chain","use_loose_as_contour","use_detail_preserve","use_geometry_space_chain","smooth_tolerance","split_angle"]),
  panel("vertex_group","Vertex Group",&["source_vertex_group","invert_source_vertex_group","use_output_vertex_group_match_by_name","vertex_group"]),
  panel("bake","Bake",&["is_baked"]),
  panel("composition","Composition",&["overscan","use_image_boundary_trimming","stroke_depth_offset"])])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=GreasePencilLineartModifierData::default();
  assert_eq!(d.edge_types,0x37);assert_eq!(d.radius,0.0025);assert!(is_disabled(&d));}
 #[test] fn boundary_is_contour(){
  let m=Mesh{positions:vec![[0.0;3],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
   edges:vec![[0,1],[1,2],[2,3],[3,0]],faces:vec![vec![0,1,2,3]],..Default::default()};
  let mut d=GreasePencilLineartModifierData::default();
  d.target_layer="Lines".into();d.target_material=Some("m".into());d.source_collection=Some("c".into());
  let s=generate_strokes(&d,&m,[0.0,0.0,1.0],&[]);
  assert_eq!(s.len(),4);assert!(s.iter().all(|x|x.edge_type&EDGE_CONTOUR!=0));}}
