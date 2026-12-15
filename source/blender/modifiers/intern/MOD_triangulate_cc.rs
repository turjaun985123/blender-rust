//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_triangulate.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_triangulate.cc";
pub const ORIGINAL_LINES: u32 = 158;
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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Triangulate",name:"Triangulate",struct_name:"TriangulateModifierData",type_id:44,kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_EDITMODE|FLAG_SUPPORTS_MAPPING|FLAG_ENABLE_IN_EDITMODE|FLAG_ACCEPTS_CVS,properties:&["quad_method","ngon_method","min_vertices","keep_custom_normals"],depends_on_time:false};
pub const FLAG_KEEP_CUSTOMLOOP_NORMALS:i32=1<<1;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum NgonMethod{Beauty=0,EarClip=1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum QuadMethod{Beauty=0,Fixed=1,Alternate=2,ShortEdge=3,LongEdge=4}
#[derive(Clone,Debug)] pub struct TriangulateModifierData{pub flag:i32,pub quad_method:QuadMethod,pub ngon_method:NgonMethod,pub min_vertices:i32}
impl Default for TriangulateModifierData{fn default()->Self{Self{flag:0,quad_method:QuadMethod::ShortEdge,ngon_method:NgonMethod::Beauty,min_vertices:4}}}
fn tri_area2(mesh:&Mesh,a:usize,b:usize,c:usize)->f32{vlen(vcross(vsub(mesh.positions[b],mesh.positions[a]),vsub(mesh.positions[c],mesh.positions[a])))}
fn quad_split(mesh:&Mesh,f:&[usize],method:QuadMethod,face_index:usize)->Vec<Vec<usize>>{
 let d02=vlen(vsub(mesh.positions[f[2]],mesh.positions[f[0]]));
 let d13=vlen(vsub(mesh.positions[f[3]],mesh.positions[f[1]]));
 let use_02=match method{QuadMethod::Fixed=>true,QuadMethod::Alternate=>face_index%2==0,
  QuadMethod::ShortEdge=>d02<=d13,QuadMethod::LongEdge=>d02>=d13,
  // Beauty: prefer the diagonal giving the more balanced areas.
  QuadMethod::Beauty=>{
   let bal02=(tri_area2(mesh,f[0],f[1],f[2])-tri_area2(mesh,f[0],f[2],f[3])).abs();
   let bal13=(tri_area2(mesh,f[1],f[2],f[3])-tri_area2(mesh,f[1],f[3],f[0])).abs();
   bal02<=bal13}};
 if use_02{vec![vec![f[0],f[1],f[2]],vec![f[0],f[2],f[3]]]}
 else{vec![vec![f[1],f[2],f[3]],vec![f[1],f[3],f[0]]]}}
/// Ear clipping in the face's dominant projection plane.
fn ear_clip(mesh:&Mesh,f:&[usize])->Vec<Vec<usize>>{
 let n=mesh.face_normal(f);
 let drop=if n[0].abs()>=n[1].abs()&&n[0].abs()>=n[2].abs(){0}else if n[1].abs()>=n[2].abs(){1}else{2};
 let proj=|v:usize|->Vec2{let p=mesh.positions[v];match drop{0=>[p[1],p[2]],1=>[p[0],p[2]],_=>[p[0],p[1]]}};
 let mut ids:Vec<usize>=f.to_vec();
 // Ensure CCW in projection.
 let mut signed=0.0f32;for i in 0..ids.len(){let a=proj(ids[i]);let b=proj(ids[(i+1)%ids.len()]);signed+=a[0]*b[1]-b[0]*a[1];}
 if signed<0.0{ids.reverse();}
 let cross2=|a:Vec2,b:Vec2,c:Vec2|(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
 let in_tri=|p:Vec2,a:Vec2,b:Vec2,c:Vec2|cross2(a,b,p)>=0.0&&cross2(b,c,p)>=0.0&&cross2(c,a,p)>=0.0;
 let mut out:Vec<Vec<usize>>=Vec::new();let mut guard=0usize;
 while ids.len()>3&&guard<10000{guard+=1;let mut clipped=false;
  for i in 0..ids.len(){
   let prev=ids[(i+ids.len()-1)%ids.len()];let cur=ids[i];let next=ids[(i+1)%ids.len()];
   if cross2(proj(prev),proj(cur),proj(next))<=0.0{continue;}
   let blocked=ids.iter().any(|&v|v!=prev&&v!=cur&&v!=next&&in_tri(proj(v),proj(prev),proj(cur),proj(next)));
   if !blocked{out.push(vec![prev,cur,next]);ids.remove(i);clipped=true;break;}}
  if !clipped{break;}}
 if ids.len()==3{out.push(ids);}
 else if ids.len()>3{for t in 1..ids.len()-1{out.push(vec![ids[0],ids[t],ids[t+1]]);}}
 // Restore original winding if we reversed.
 if signed<0.0{for t in &mut out{t.reverse();}}
 out}
pub fn triangulate_mesh(d:&TriangulateModifierData,mesh:&Mesh)->Mesh{
 let mut out=mesh.clone();out.faces.clear();out.face_materials.clear();
 for (fi,f) in mesh.faces.iter().enumerate(){
  let tris=if f.len()<3||(f.len() as i32)<d.min_vertices{vec![f.clone()]}
   else if f.len()==3{vec![f.clone()]}
   else if f.len()==4{quad_split(mesh,f,d.quad_method,fi)}
   else{match d.ngon_method{NgonMethod::EarClip|NgonMethod::Beauty=>ear_clip(mesh,f)}};
  let m=mesh.face_materials.get(fi).copied();
  for t in tris{out.faces.push(t);if let Some(m)=m{out.face_materials.push(m);}}}
 out.rebuild_edges();out}
pub fn modify_mesh(d:&TriangulateModifierData,mesh:&Mesh)->Mesh{triangulate_mesh(d,mesh)}
#[cfg(test)] mod tests{use super::*;
#[test] fn quad_short_edge(){let m=Mesh{positions:vec![[0.,0.,0.],[2.,0.,0.],[3.,1.,0.],[0.,1.,0.]],faces:vec![vec![0,1,2,3]],..Default::default()};
 let o=modify_mesh(&TriangulateModifierData::default(),&m);assert_eq!(o.faces.len(),2);}
#[test] fn pentagon_earclip(){let mut p=Vec::new();for i in 0..5{let a=i as f32*std::f32::consts::TAU/5.0;p.push([a.cos(),a.sin(),0.0]);}
 let m=Mesh{positions:p,faces:vec![vec![0,1,2,3,4]],..Default::default()};
 assert_eq!(modify_mesh(&TriangulateModifierData::default(),&m).faces.len(),3);}}

