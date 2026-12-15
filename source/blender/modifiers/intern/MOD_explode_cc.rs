//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_explode.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_explode.cc";
pub const ORIGINAL_LINES: u32 = 1253;
pub const STATUS: &str = "written-partial: particle-system lookup, kd-tree face assignment and exact edge-cut remap tables omitted (particle assignment supplied, faces duplicated per particle)";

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
pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Explode",name:"Explode",struct_name:"ExplodeModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH,icon:"ICON_MOD_EXPLODE",properties:&["use_edge_cut","use_size","show_alive","show_dead","show_unborn","protect"],depends_on_time:true,has_deform:false,has_modify_mesh:true,has_panel:true};
pub const FLAG_CALC_FACES:i32=1<<0;pub const FLAG_PA_SIZE:i32=1<<1;pub const FLAG_EDGE_CUT:i32=1<<2;
pub const FLAG_UNBORN:i32=1<<3;pub const FLAG_ALIVE:i32=1<<4;pub const FLAG_DEAD:i32=1<<5;pub const FLAG_INVERT_VGROUP:i32=1<<6;
pub const PARS_UNBORN:i32=0;pub const PARS_ALIVE:i32=1;pub const PARS_DEAD:i32=2;
#[derive(Clone,Debug)]pub struct ExplodeModifierData{pub facepa:Vec<i32>,pub flag:i32,pub vgroup:i16,pub protect:f32,pub uvname:String}
impl Default for ExplodeModifierData{fn default()->Self{Self{facepa:Vec::new(),flag:FLAG_UNBORN|FLAG_ALIVE|FLAG_DEAD,vgroup:0,protect:0.0,uvname:String::new()}}}
#[derive(Clone,Copy,Debug)]pub struct Particle{pub position:Vec3,pub velocity:Vec3,pub size:f32,pub time:f32,pub lifetime:f32,pub alive:i32,pub rotation:[[f32;3];3]}
impl Default for Particle{fn default()->Self{Self{position:[0.0;3],velocity:[0.0;3],size:1.0,time:0.0,lifetime:1.0,alive:PARS_ALIVE,rotation:[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]}}}
pub fn depends_on_time()->bool{true}
pub fn required_deform(d:&ExplodeModifierData)->bool{d.vgroup!=0}
/// Vertex protection: random value pulled toward 0.5 by `protect`;
/// vertices below their (optionally inverted) group weight are kept.
pub fn protected_vertices(d:&ExplodeModifierData,mesh:&Mesh,seed:i32)->Vec<bool>{
 if d.vgroup==0{return vec![false;mesh.positions.len()];}
 let group=Some((d.vgroup-1) as u32);let invert=d.flag&FLAG_INVERT_VGROUP!=0;
 (0..mesh.positions.len()).map(|i|{let val=(1.0-d.protect)*hash01(seed,i,7)+d.protect*0.5;
  let w=mesh.weight(i,group);let w=if invert{1.0-w}else{w};val<w}).collect()}
/// Explode: each face is duplicated and moved with its assigned particle
/// (facepa index, or particle count for unassigned). Faces whose particle
/// state is hidden, or not yet born at `ctime`, stay in place. Age is
/// written to corner UV u (v=0.5), as upstream.
pub fn modify_mesh(d:&ExplodeModifierData,mesh:&Mesh,particles:&[Particle],ctime:f32)->Mesh{
 if particles.is_empty(){return mesh.clone();}
 let mut out=Mesh::default();out.vertex_group_names=mesh.vertex_group_names.clone();
 for (fi,f) in mesh.faces.iter().enumerate(){
  let pa_idx=d.facepa.get(fi).copied().unwrap_or(particles.len() as i32);
  let pa=if pa_idx>=0&&(pa_idx as usize)<particles.len(){Some(&particles[pa_idx as usize])}else{None};
  let hidden=match pa{Some(p)=>(p.alive==PARS_UNBORN&&d.flag&FLAG_UNBORN==0)
   ||(p.alive==PARS_ALIVE&&d.flag&FLAG_ALIVE==0)||(p.alive==PARS_DEAD&&d.flag&FLAG_DEAD==0),None=>true};
  let active=pa.filter(|p|!hidden&&ctime>=p.time);
  let center={let mut s=[0.0f32;3];for &v in f{s=vadd(s,mesh.positions[v]);}vscale(s,1.0/f.len().max(1) as f32)};
  let age=match active{Some(p)=>safe_div(ctime-p.time,p.lifetime),None=>0.0};
  let mut nf=Vec::new();
  for &v in f{let mut pos=mesh.positions[v];
   if let Some(p)=active{let local=vsub(pos,center);
    let local=if d.flag&FLAG_PA_SIZE!=0{vscale(local,p.size)}else{local};
    let rot=[p.rotation[0][0]*local[0]+p.rotation[1][0]*local[1]+p.rotation[2][0]*local[2],
             p.rotation[0][1]*local[0]+p.rotation[1][1]*local[1]+p.rotation[2][1]*local[2],
             p.rotation[0][2]*local[0]+p.rotation[1][2]*local[1]+p.rotation[2][2]*local[2]];
    pos=vadd(p.position,vadd(rot,vscale(p.velocity,(ctime-p.time).max(0.0))));}
   out.positions.push(pos);out.deform.push(mesh.deform.get(v).cloned().unwrap_or_default());
   out.corner_uvs.push([age,0.5]);nf.push(out.positions.len()-1);}
  out.faces.push(nf);
  out.face_materials.push(mesh.face_materials.get(fi).copied().unwrap_or(0));}
 out.rebuild_edges();out}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("explode","Explode",&["use_edge_cut","use_size","show_alive","show_dead","show_unborn","vertex_group","protect"])]}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults(){let d=ExplodeModifierData::default();assert_eq!(d.flag,FLAG_UNBORN|FLAG_ALIVE|FLAG_DEAD);assert!(depends_on_time());}
 #[test]fn face_moves_with_particle(){let m=Mesh{positions:vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]],faces:vec![vec![0,1,2]],..Default::default()};
  let mut d=ExplodeModifierData::default();d.facepa=vec![0];
  let p=Particle{position:[10.0,0.0,0.0],..Default::default()};
  let out=modify_mesh(&d,&m,&[p],0.0);assert!(out.positions.iter().all(|q|q[0]>9.0));assert_eq!(out.corner_uvs[0],[0.0,0.5]);}
 #[test]fn hidden_state_stays(){let m=Mesh{positions:vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]],faces:vec![vec![0,1,2]],..Default::default()};
  let mut d=ExplodeModifierData::default();d.facepa=vec![0];d.flag&=!FLAG_DEAD;
  let p=Particle{position:[10.0,0.0,0.0],alive:PARS_DEAD,..Default::default()};
  assert_eq!(modify_mesh(&d,&m,&[p],0.0).positions[0],[0.0,0.0,0.0]);}}
