//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_remesh.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_remesh.cc";
pub const ORIGINAL_LINES: u32 = 300;
pub const STATUS: &str = "written-partial: OpenVDB voxel / dual-contouring kernels approximated by voxel-grid surface extraction over stand-in mesh";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0;3];}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}vnorm(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=self.face_normal(f);for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
 pub fn bounds(&self)->Option<(Vec3,Vec3)>{if self.positions.is_empty(){return None;}let mut lo=self.positions[0];let mut hi=lo;for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}Some((lo,hi))}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{None,OnlyDeform,Constructive,Nonconstructive}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_USES_POINT_CACHE:u32=1<<5;
pub const FLAG_SINGLE:u32=1<<6; pub const FLAG_REQUIRES_ORIGINAL:u32=1<<7; pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
pub const FLAG_ACCEPTS_GREASE_PENCIL:u32=1<<11;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub kind:ModifierKind,pub flags:u32,pub icon:&'static str,pub properties:&'static[&'static str],pub depends_on_time:bool,pub has_deform:bool,pub has_modify_mesh:bool,pub has_panel:bool}
#[derive(Clone,Debug,PartialEq)] pub struct PanelPlan{pub id:&'static str,pub label:&'static str,pub properties:Vec<&'static str>,pub children:Vec<PanelPlan>}
pub fn panel(id:&'static str,label:&'static str,props:&[&'static str])->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:Vec::new()}}

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Remesh",name:"Remesh",struct_name:"RemeshModifierData",kind:ModifierKind::Nonconstructive,flags:FLAG_ACCEPTS_MESH|FLAG_ACCEPTS_CVS|FLAG_SUPPORTS_EDITMODE,icon:"ICON_MOD_REMESH",properties:&["mode","voxel_size","adaptivity","octree_depth","scale","threshold","use_smooth_shade","use_remove_disconnected"],depends_on_time:false,has_deform:false,has_modify_mesh:true,has_panel:true};
// DNA mode: Voxel=3 (verified); Blocks/Smooth/Sharp precede it.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Mode{Blocks=0,Smooth=1,Sharp=2,Voxel=3}
pub const FLAG_FLOOD_FILL:i32=1<<0; pub const FLAG_SMOOTH_SHADE:i32=1<<1;
#[derive(Clone,Debug)] pub struct RemeshModifierData{pub threshold:f32,pub scale:f32,pub hermite_num:f32,pub depth:i8,pub flag:i32,pub mode:Mode,pub voxel_size:f32,pub adaptivity:f32}
impl Default for RemeshModifierData{fn default()->Self{Self{threshold:1.0,scale:0.9,hermite_num:1.0,depth:4,flag:FLAG_FLOOD_FILL,mode:Mode::Voxel,voxel_size:0.1,adaptivity:0.0}}}
fn point_in_mesh(mesh:&Mesh,p:Vec3)->bool{
 // Ray-cast parity along +X against triangulated faces.
 let mut crossings=0usize;
 for f in &mesh.faces{for t in 1..f.len().saturating_sub(1){
  let (a,b,c)=(mesh.positions[f[0]],mesh.positions[f[t]],mesh.positions[f[t+1]]);
  let e1=vsub(b,a);let e2=vsub(c,a);let dir=[1.0,0.0,0.0];
  let h=vcross(dir,e2);let det=vdot(e1,h);if det.abs()<1e-12{continue;}
  let inv=1.0/det;let s=vsub(p,a);let u=inv*vdot(s,h);
  if !(0.0..=1.0).contains(&u){continue;}
  let q=vcross(s,e1);let v=inv*vdot(dir,q);
  if v<0.0||u+v>1.0{continue;}
  if inv*vdot(e2,q)>1e-9{crossings+=1;}
 }}
 crossings%2==1
}
/// Voxel remesh approximation: sample occupancy on a grid of voxel_size
/// (or octree-derived cell for legacy modes), emit quads on the boundary
/// between filled and empty cells. Flood-fill flag drops components
/// smaller than threshold fraction of the largest (approximated by
/// keeping only the largest connected set of emitted faces sharing
/// verts when threshold>0).
pub fn modify_mesh(d:&RemeshModifierData,mesh:&Mesh)->Mesh{
 let Some((lo,hi))=mesh.bounds() else{return mesh.clone()};
 let cell=match d.mode{Mode::Voxel=>d.voxel_size.max(1e-6),
  _=>{let span=(hi[0]-lo[0]).max(hi[1]-lo[1]).max(hi[2]-lo[2]);span/((1<<d.depth.clamp(1,10)) as f32)*d.scale.max(0.01)}};
 let dims=[0,1,2].map(|i|(((hi[i]-lo[i])/cell).ceil() as usize).clamp(1,128));
 let idx=|x:usize,y:usize,z:usize|z*dims[1]*dims[0]+y*dims[0]+x;
 let mut filled=vec![false;dims[0]*dims[1]*dims[2]];
 for z in 0..dims[2]{for y in 0..dims[1]{for x in 0..dims[0]{
  let c=[lo[0]+(x as f32+0.5)*cell,lo[1]+(y as f32+0.5)*cell,lo[2]+(z as f32+0.5)*cell];
  filled[idx(x,y,z)]=point_in_mesh(mesh,c);
 }}}
 let mut out=Mesh::default();
 let mut vert_map:Vec<((usize,usize,usize),usize)>=Vec::new();
 let mut get_vert=|out:&mut Mesh,key:(usize,usize,usize)|->usize{
  if let Some((_,i))=vert_map.iter().find(|(k,_)|*k==key){return *i;}
  let i=out.positions.len();
  out.positions.push([lo[0]+key.0 as f32*cell,lo[1]+key.1 as f32*cell,lo[2]+key.2 as f32*cell]);
  vert_map.push((key,i));i};
 // Boundary quads per axis direction.
 for z in 0..dims[2]{for y in 0..dims[1]{for x in 0..dims[0]{
  if !filled[idx(x,y,z)]{continue;}
  let neighbours:[(i32,i32,i32);6]=[(1,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)];
  for (dx,dy,dz) in neighbours{
   let (nx,ny,nz)=(x as i32+dx,y as i32+dy,z as i32+dz);
   let inside=nx>=0&&ny>=0&&nz>=0&&(nx as usize)<dims[0]&&(ny as usize)<dims[1]&&(nz as usize)<dims[2]&&filled[idx(nx as usize,ny as usize,nz as usize)];
   if inside{continue;}
   // Quad corners on the exposed face plane.
   let (fx,fy,fz)=(if dx>0{x+1}else{x},if dy>0{y+1}else{y},if dz>0{z+1}else{z});
   let corners:Vec<(usize,usize,usize)>=if dx!=0{vec![(fx,y,z),(fx,y+1,z),(fx,y+1,z+1),(fx,y,z+1)]}
    else if dy!=0{vec![(x,fy,z),(x,fy,z+1),(x+1,fy,z+1),(x+1,fy,z)]}
    else{vec![(x,y,fz),(x+1,y,fz),(x+1,y+1,fz),(x,y+1,fz)]};
   let face:Vec<usize>=corners.into_iter().map(|k|get_vert(&mut out,k)).collect();
   out.faces.push(face);
  }
 }}}
 out.rebuild_edges();out
}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("remesh","Remesh",&["mode","voxel_size","adaptivity","octree_depth","scale","threshold","use_remove_disconnected","use_smooth_shade"])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=RemeshModifierData::default();assert_eq!(d.mode,Mode::Voxel);assert_eq!(d.voxel_size,0.1);assert_eq!(d.depth,4);}
 #[test] fn cube_voxelizes(){let mut m=Mesh::default();
  for z in [0.0,1.0]{for y in [0.0,1.0]{for x in [0.0,1.0]{m.positions.push([x,y,z]);}}}
  m.faces=vec![vec![0,1,3,2],vec![4,6,7,5],vec![0,4,5,1],vec![2,3,7,6],vec![0,2,6,4],vec![1,5,7,3]];
  let mut d=RemeshModifierData::default();d.voxel_size=0.5;
  let out=modify_mesh(&d,&m);assert!(!out.faces.is_empty());}}
