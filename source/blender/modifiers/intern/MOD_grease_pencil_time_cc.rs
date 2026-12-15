//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_grease_pencil_time.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_grease_pencil_time.cc";
pub const ORIGINAL_LINES: u32 = 703;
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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"GreasePencilTime",name:"TimeOffset",struct_name:"GreasePencilTimeModifierData",kind:ModifierKind::Nonconstructive,flags:FLAG_ACCEPTS_GREASE_PENCIL|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE|FLAG_SUPPORTS_MAPPING,icon:"ICON_MOD_TIME",properties:&["mode","offset","frame_scale","use_keep_loop","use_custom_frame_range","frame_start","frame_end","segments"],depends_on_time:true,has_deform:false,has_modify_mesh:false,has_panel:true};
pub const FLAG_KEEP_LOOP:i32=1<<0; pub const FLAG_CUSTOM_RANGE:i32=1<<1;
pub const MODE_NORMAL:i32=0; pub const MODE_REVERSE:i32=1; pub const MODE_FIX:i32=2; pub const MODE_PINGPONG:i32=3; pub const MODE_CHAIN:i32=4;
pub const SEG_NORMAL:i32=0; pub const SEG_REVERSE:i32=1; pub const SEG_PINGPONG:i32=2;
#[derive(Clone,Debug,PartialEq)] pub struct Segment{pub name:String,pub segment_start:i32,pub segment_end:i32,pub segment_mode:i32,pub segment_repeat:i32}
impl Default for Segment{fn default()->Self{Self{name:"Segment".to_string(),segment_start:1,segment_end:2,segment_mode:SEG_NORMAL,segment_repeat:1}}}
#[derive(Clone,Debug)] pub struct GreasePencilTimeModifierData{pub influence:Influence,pub flag:i32,pub offset:i32,pub frame_scale:f32,pub mode:i32,pub sfra:i32,pub efra:i32,pub segments:Vec<Segment>,pub segment_active_index:i32}
impl Default for GreasePencilTimeModifierData{fn default()->Self{Self{influence:Influence::default(),flag:FLAG_KEEP_LOOP,offset:1,frame_scale:1.0,mode:MODE_NORMAL,sfra:1,efra:250,segments:vec![Segment::default()],segment_active_index:0}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct FrameRange{pub sfra:i32,pub efra:i32}
impl FrameRange{
 pub fn is_empty(&self)->bool{self.efra<self.sfra}
 pub fn duration(&self)->i32{(self.efra+1-self.sfra).max(0)}
 pub fn shift(&self,n:i32)->Self{Self{sfra:self.sfra+n,efra:self.efra+n}}}
/// Keys covering the range, including the key before/after it.
pub fn find_key_range(sorted_keys:&[i32],range:FrameRange)->(usize,usize){
 let (mut lo,mut hi)=(0usize,sorted_keys.len());
 for i in 0..sorted_keys.len(){let irev=sorted_keys.len()-1-i;
  if sorted_keys[irev]<=range.sfra{lo=irev;break;}}
 for i in lo..sorted_keys.len(){if sorted_keys[i]>range.efra{hi=i;break;}}
 (lo,hi)}
#[derive(Clone,Copy,Debug)] pub struct TimeMapping{pub offset:f32,pub scale:f32,pub use_loop:bool}
impl TimeMapping{
 pub fn new(d:&GreasePencilTimeModifierData)->Self{Self{offset:d.offset as f32,scale:d.frame_scale,use_loop:d.flag&FLAG_KEEP_LOOP!=0}}
 pub fn to_scene_time(&self,local:f32)->f32{(local-self.offset)/self.scale}
 pub fn to_local_time(&self,scene:f32)->f32{scene*self.scale+self.offset}
 pub fn scene_after_local(&self,local:i32)->i32{self.to_scene_time(local as f32).ceil() as i32}
 pub fn local_before_scene(&self,scene:i32)->i32{self.to_local_time(scene as f32).floor() as i32}
 pub fn local_after_scene(&self,scene:i32)->i32{self.to_local_time(scene as f32).ceil() as i32}}
pub fn calculate_repetitions(m:&TimeMapping,src:FrameRange,dst:FrameRange)->(i32,i32){
 if !m.use_loop{return(0,1);}
 let duration=src.duration(); if duration<=0{return(0,0);}
 let gp_dst=FrameRange{sfra:m.local_before_scene(dst.sfra),efra:m.local_after_scene(dst.efra)};
 let start=((gp_dst.sfra-src.sfra) as f32/duration as f32).floor() as i32;
 let count=((gp_dst.efra-src.sfra) as f32/duration as f32).floor() as i32+1-start;
 (start,count)}
pub type FrameMap=std::collections::BTreeMap<i32,i32>; // scene key -> drawing id
fn insert_forward(m:&TimeMapping,frames:&FrameMap,keys:&[i32],src:FrameRange,dst:FrameRange,out:&mut FrameMap){
 let offset=dst.sfra-src.sfra;
 for &key in keys{let insert=key.max(src.sfra);if insert>src.efra{continue;}
  out.insert(m.scene_after_local(insert+offset),frames[&key]);}}
fn insert_reverse(m:&TimeMapping,frames:&FrameMap,keys:&[i32],src:FrameRange,dst:FrameRange,out:&mut FrameMap){
 let offset=dst.sfra-src.sfra;
 for i in 0..keys.len(){let irev=keys.len()-1-i;let key=keys[irev];
  let end_key=if irev+1<keys.len(){keys[irev+1].min(src.efra+1)}else{src.efra+1};
  if end_key<src.sfra{return;}
  let key_rev=src.efra+1-(end_key-src.sfra);
  out.insert(m.scene_after_local(key_rev+offset),frames[&key]);}}
fn src_keys<'a>(keys:&'a[i32],src:FrameRange)->&'a[i32]{let(lo,hi)=find_key_range(keys,src);&keys[lo..hi]}
pub fn fill_forward(m:&TimeMapping,frames:&FrameMap,keys:&[i32],src:FrameRange,dst:FrameRange,out:&mut FrameMap){
 let(start,count)=calculate_repetitions(m,src,dst);let sk=src_keys(keys,src);
 let mut range=src.shift(start*src.duration());
 for _ in 0..count{insert_forward(m,frames,sk,src,range,out);range=range.shift(src.duration());}}
pub fn fill_reverse(m:&TimeMapping,frames:&FrameMap,keys:&[i32],src:FrameRange,dst:FrameRange,out:&mut FrameMap){
 let(start,count)=calculate_repetitions(m,src,dst);let sk=src_keys(keys,src);
 let mut range=src.shift(start*src.duration());
 for _ in 0..count{insert_reverse(m,frames,sk,src,range,out);range=range.shift(src.duration());}}
pub fn fill_ping_pong(m:&TimeMapping,frames:&FrameMap,keys:&[i32],src:FrameRange,dst:FrameRange,out:&mut FrameMap){
 let ping=FrameRange{sfra:src.sfra,efra:src.efra-1};
 let pong=FrameRange{sfra:src.sfra+1,efra:src.efra};
 let full=FrameRange{sfra:src.sfra,efra:2*src.efra-src.sfra-1};
 let(start,count)=calculate_repetitions(m,full,dst);let sk=src_keys(keys,src);
 let mut range=src.shift(start*full.duration());
 for _ in 0..count{
  insert_forward(m,frames,sk,src,range,out);range=range.shift(ping.duration());
  insert_reverse(m,frames,sk,src,range,out);range=range.shift(pong.duration());}}
pub fn fill_chain(d:&GreasePencilTimeModifierData,m:&TimeMapping,frames:&FrameMap,keys:&[i32],src:FrameRange,dst:FrameRange,out:&mut FrameMap){
 if d.segments.is_empty(){return;}
 let base=|s:&Segment|FrameRange{sfra:s.segment_start.min(s.segment_end),efra:s.segment_start.max(s.segment_end)};
 let full_dur=|s:&Segment|{let b=base(s);let bd=if s.segment_mode==SEG_PINGPONG{b.duration()*2-2}else{b.duration()};s.segment_repeat*bd};
 let total:i32=d.segments.iter().map(|s|full_dur(s)).sum();
 let full=FrameRange{sfra:src.sfra,efra:src.sfra+total-1};
 let(start,count)=calculate_repetitions(m,full,dst);
 let mut range=src.shift(start*full.duration());
 for _ in 0..count{for seg in &d.segments{let b=base(seg);
  for _ in 0..seg.segment_repeat{match seg.segment_mode{
   SEG_REVERSE=>{insert_reverse(m,frames,keys,b,range,out);range=range.shift(b.duration());}
   SEG_PINGPONG=>{let ping=FrameRange{sfra:b.sfra,efra:b.efra-1};
    insert_forward(m,frames,keys,ping,range,out);range=range.shift(ping.duration());
    let pong=FrameRange{sfra:b.sfra+1,efra:b.efra};
    insert_reverse(m,frames,keys,pong,range,out);range=range.shift(pong.duration());}
   _=>{insert_forward(m,frames,keys,b,range,out);range=range.shift(b.duration());}}}}}}
/// Build the destination timeline for one layer.
pub fn fill_scene_timeline(d:&GreasePencilTimeModifierData,scene_range:FrameRange,frames:&FrameMap,dst:FrameRange)->FrameMap{
 let m=TimeMapping::new(d);
 let keys:Vec<i32>=frames.keys().copied().collect();
 let custom=if d.flag&FLAG_CUSTOM_RANGE!=0{FrameRange{sfra:d.sfra,efra:d.efra}}else{scene_range};
 let mut out=FrameMap::new();
 match d.mode{
  MODE_REVERSE=>fill_reverse(&m,frames,&keys,custom,dst,&mut out),
  MODE_FIX=>{let src=FrameRange{sfra:d.offset,efra:d.offset};
   let dst_range=FrameRange{sfra:m.local_before_scene(dst.sfra),efra:m.local_after_scene(dst.efra)};
   insert_forward(&m,frames,src_keys(&keys,src),src,dst_range,&mut out);}
  MODE_PINGPONG=>fill_ping_pong(&m,frames,&keys,custom,dst,&mut out),
  MODE_CHAIN=>fill_chain(d,&m,frames,&keys,scene_range,dst,&mut out),
  _=>fill_forward(&m,frames,&keys,custom,dst,&mut out)}
 out}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("time","TimeOffset",&["mode","offset","frame_scale","use_keep_loop","segments","segment_mode","segment_start","segment_end","segment_repeat"],vec![panel("custom_range","Custom Range",&["use_custom_frame_range","frame_start","frame_end"]),influence_panel()])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=GreasePencilTimeModifierData::default();assert_eq!(d.offset,1);assert_eq!(d.segments.len(),1);assert_eq!(d.efra,250);}
 #[test] fn forward_offset(){let mut frames=FrameMap::new();frames.insert(1,10);frames.insert(2,20);
  let mut d=GreasePencilTimeModifierData::default();d.offset=0;d.flag=0;
  let out=fill_scene_timeline(&d,FrameRange{sfra:1,efra:2},&frames,FrameRange{sfra:1,efra:2});
  assert_eq!(out[&1],10);assert_eq!(out[&2],20);}
 #[test] fn reverse_swaps(){let mut frames=FrameMap::new();frames.insert(1,10);frames.insert(2,20);
  let mut d=GreasePencilTimeModifierData::default();d.offset=0;d.flag=0;d.mode=MODE_REVERSE;
  let out=fill_scene_timeline(&d,FrameRange{sfra:1,efra:2},&frames,FrameRange{sfra:1,efra:2});
  assert_eq!(out[&1],20);}}
