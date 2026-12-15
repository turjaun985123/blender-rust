//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_weld.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_weld.cc";
pub const ORIGINAL_LINES: u32 = 201;
pub const STATUS: &str = "written";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Weld",name:"Weld",struct_name:"WeldModifierData",type_id:55,kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_MAPPING|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE|FLAG_ACCEPTS_CVS,properties:&["mode","merge_threshold","loose_edges","vertex_group","invert_vertex_group"],depends_on_time:false};
pub const FLAG_INVERT_VGROUP:i8=1<<0;pub const FLAG_LOOSE_EDGES:i8=1<<1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum WeldMode{All=0,Connected=1}
#[derive(Clone,Debug)] pub struct WeldModifierData{pub merge_dist:f32,pub defgrp_name:String,pub mode:WeldMode,pub flag:i8}
impl Default for WeldModifierData{fn default()->Self{Self{merge_dist:0.001,defgrp_name:String::new(),mode:WeldMode::All,flag:0}}}
pub fn selection_from_vertex_group(mesh:&Mesh,group:Option<u32>,invert:bool)->Vec<bool>{
 (0..mesh.positions.len()).map(|v|match group{None=>true,Some(g)=>(mesh.weight(v,Some(g))>0.0)!=invert}).collect()}
struct UnionFind{parent:Vec<usize>}
impl UnionFind{fn new(n:usize)->Self{Self{parent:(0..n).collect()}}
 fn find(&mut self,x:usize)->usize{if self.parent[x]!=x{let r=self.find(self.parent[x]);self.parent[x]=r;}self.parent[x]}
 fn union(&mut self,a:usize,b:usize){let ra=self.find(a);let rb=self.find(b);if ra!=rb{self.parent[rb.max(ra)]=ra.min(rb);}}}
/// Merge selected verts within merge_dist. All: any pair. Connected:
/// only edge-connected pairs (loose edges optionally included).
pub fn calculate_weld(d:&WeldModifierData,mesh:&Mesh)->Mesh{
 let group=mesh.group_index(&d.defgrp_name);
 let invert=d.flag&FLAG_INVERT_VGROUP!=0;
 let selected=selection_from_vertex_group(mesh,group,invert);
 let n=mesh.positions.len();let mut uf=UnionFind::new(n);
 let close=|a:usize,b:usize|vlen(vsub(mesh.positions[a],mesh.positions[b]))<=d.merge_dist;
 match d.mode{
  WeldMode::All=>{for a in 0..n{if !selected[a]{continue;}
   for b in a+1..n{if selected[b]&&close(a,b){uf.union(a,b);}}}}
  WeldMode::Connected=>{
   let mut edges=mesh.edges.clone();
   if edges.is_empty(){let mut m=mesh.clone();m.rebuild_edges();edges=m.edges;}
   let face_edges:Vec<[usize;2]>={let mut m=mesh.clone();m.rebuild_edges();m.edges};
   for e in edges{
    let loose=!face_edges.contains(&e)&&!face_edges.contains(&[e[1],e[0]]);
    if loose&&d.flag&FLAG_LOOSE_EDGES==0{continue;}
    if selected[e[0]]&&selected[e[1]]&&close(e[0],e[1]){uf.union(e[0],e[1]);}}}}
 // Remap to representative (lowest index), averaging merged positions.
 let mut reps:Vec<usize>=Vec::new();let mut remap=vec![0usize;n];
 for v in 0..n{let r=uf.find(v);
  remap[v]=match reps.iter().position(|x|*x==r){Some(i)=>i,None=>{reps.push(r);reps.len()-1}};}
 let mut out=Mesh{vertex_group_names:mesh.vertex_group_names.clone(),..Default::default()};
 out.positions=vec![[0.0;3];reps.len()];
 let mut counts=vec![0usize;reps.len()];
 for v in 0..n{out.positions[remap[v]]=vadd(out.positions[remap[v]],mesh.positions[v]);counts[remap[v]]+=1;}
 for i in 0..reps.len(){out.positions[i]=vscale(out.positions[i],1.0/counts[i] as f32);}
 out.deform=vec![Vec::new();reps.len()];
 for v in 0..n{if let Some(dv)=mesh.deform.get(v){
  for (g,w) in dv{let cur=out.weight(remap[v],Some(*g));out.set_weight(remap[v],*g,cur.max(*w));}}}
 for (fi,f) in mesh.faces.iter().enumerate(){
  let mut nf:Vec<usize>=Vec::new();
  for &v in f{let r=remap[v];if nf.last()!=Some(&r){nf.push(r);}}
  if nf.len()>1&&nf.first()==nf.last(){nf.pop();}
  if nf.len()>=3{out.faces.push(nf);
   if let Some(m)=mesh.face_materials.get(fi){out.face_materials.push(*m);}}}
 out.rebuild_edges();out}
pub fn modify_mesh(d:&WeldModifierData,mesh:&Mesh)->Mesh{calculate_weld(d,mesh)}
#[cfg(test)] mod tests{use super::*;
#[test] fn merge_duplicates(){let m=Mesh{positions:vec![[0.,0.,0.],[0.,0.,0.],[1.,0.,0.],[1.,1.,0.]],
 faces:vec![vec![0,2,3],vec![1,2,3]],..Default::default()};
 let o=modify_mesh(&WeldModifierData::default(),&m);assert_eq!(o.positions.len(),3);}
#[test] fn connected_only_edges(){let m=Mesh{positions:vec![[0.,0.,0.],[0.,0.,0.],[1.,0.,0.]],
 faces:vec![vec![0,2,2]],edges:vec![[0,2]],..Default::default()};
 let mut d=WeldModifierData::default();d.mode=WeldMode::Connected;
 assert_eq!(modify_mesh(&d,&m).positions.len(),3);}}

