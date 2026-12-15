//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_mesh_to_volume.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_mesh_to_volume.cc";
pub const ORIGINAL_LINES: u32 = 223;
pub const STATUS: &str = "written-partial: dense voxel grid instead of OpenVDB fog-volume grid";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Mesh to Volume",name:"Mesh to Volume",struct_name:"MeshToVolumeModifierData",kind:ModifierKind::Constructive,flags:0,icon:"ICON_VOLUME_DATA",properties:&["object","density","interior_band_width","resolution_mode","voxel_amount","voxel_size"],depends_on_time:false,has_deform:false,has_modify_mesh:false,has_panel:true};
pub const RES_VOXEL_AMOUNT:i32=0; pub const RES_VOXEL_SIZE:i32=1;
#[derive(Clone,Debug)] pub struct MeshToVolumeModifierData{pub object:Option<String>,pub resolution_mode:i32,pub voxel_size:f32,pub voxel_amount:i32,pub interior_band_width:f32,pub density:f32}
impl Default for MeshToVolumeModifierData{fn default()->Self{Self{object:None,resolution_mode:RES_VOXEL_AMOUNT,
 // init_data overrides the zeroed DNA defaults:
 voxel_size:0.1,voxel_amount:32,interior_band_width:0.2,density:1.0}}}
pub fn is_disabled(_d:&MeshToVolumeModifierData)->bool{false} // no is_disabled upstream
/// Voxel size from the resolution settings; None = pass input through
/// (amount < 1, or size < 1e-5, matching upstream guards).
pub fn compute_voxel_size(d:&MeshToVolumeModifierData,bounds:(Vec3,Vec3))->Option<f32>{
 match d.resolution_mode{
  RES_VOXEL_AMOUNT=>{if d.voxel_amount<1{return None;}
   let extent=vsub(bounds.1,bounds.0);
   let longest=extent[0].max(extent[1]).max(extent[2]);
   Some(longest/d.voxel_amount as f32)}
  _=>{if d.voxel_size<1e-5{None}else{Some(d.voxel_size)}}}}
#[derive(Clone,Debug,PartialEq)] pub struct VolumeGrid{pub name:String,pub dims:[usize;3],pub origin:Vec3,pub voxel_size:f32,pub density:Vec<f32>}
fn ray_hits_triangle(origin:Vec3,dir:Vec3,a:Vec3,b:Vec3,c:Vec3)->bool{
 let e1=vsub(b,a);let e2=vsub(c,a);let p=vcross(dir,e2);let det=vdot(e1,p);
 if det.abs()<1e-12{return false;}
 let inv=1.0/det;let t=vsub(origin,a);
 let u=vdot(t,p)*inv;if !(0.0..=1.0).contains(&u){return false;}
 let q=vcross(t,e1);let v=vdot(dir,q)*inv;
 v>=0.0&&u+v<=1.0&&vdot(e2,q)*inv>1e-9}
pub fn point_inside_mesh(mesh:&Mesh,p:Vec3)->bool{
 let mut hits=0usize;
 for f in &mesh.faces{for i in 1..f.len().saturating_sub(1){
  if ray_hits_triangle(p,[1.0,0.0,0.0],mesh.positions[f[0]],mesh.positions[f[i]],mesh.positions[f[i+1]]){hits+=1;}}}
 hits%2==1}
/// Fog density grid: full density inside, linear falloff across the
/// interior band measured to the nearest vertex (stand-in distance).
pub fn mesh_to_volume(d:&MeshToVolumeModifierData,mesh:&Mesh)->Option<VolumeGrid>{
 if d.object.is_none()||mesh.positions.is_empty(){return None;}
 let bounds=mesh.bounds()?;
 let voxel=compute_voxel_size(d,bounds)?;
 if voxel<=0.0{return None;}
 let pad=d.interior_band_width.max(voxel);
 let origin=vsub(bounds.0,[pad,pad,pad]);
 let extent=vadd(vsub(bounds.1,bounds.0),[2.0*pad,2.0*pad,2.0*pad]);
 let dims=[0,1,2].map(|i|((extent[i]/voxel).ceil() as usize).max(1));
 let mut density=vec![0.0f32;dims[0]*dims[1]*dims[2]];
 for z in 0..dims[2]{for y in 0..dims[1]{for x in 0..dims[0]{
  let p=[origin[0]+(x as f32+0.5)*voxel,origin[1]+(y as f32+0.5)*voxel,origin[2]+(z as f32+0.5)*voxel];
  let idx=x+dims[0]*(y+dims[1]*z);
  if point_inside_mesh(mesh,p){density[idx]=d.density;}
  else if d.interior_band_width>0.0{
   let nearest=mesh.positions.iter().map(|&v|vdist(p,v)).fold(f32::INFINITY,f32::min);
   if nearest<d.interior_band_width{
    density[idx]=d.density*(1.0-nearest/d.interior_band_width)*0.5;}}}}}
 Some(VolumeGrid{name:"density".to_string(),dims,origin,voxel_size:voxel,density})}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("mesh_to_volume","Mesh to Volume",&["object","density","interior_band_width","resolution_mode","voxel_amount","voxel_size"])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn init_defaults(){let d=MeshToVolumeModifierData::default();
  assert_eq!(d.voxel_amount,32);assert_eq!(d.voxel_size,0.1);assert_eq!(d.density,1.0);}
 #[test] fn guards(){let mut d=MeshToVolumeModifierData::default();d.voxel_amount=0;
  assert!(compute_voxel_size(&d,([0.0;3],[1.0;3])).is_none());
  d.resolution_mode=RES_VOXEL_SIZE;d.voxel_size=0.0;
  assert!(compute_voxel_size(&d,([0.0;3],[1.0;3])).is_none());}
 #[test] fn cube_has_density(){
  let m=Mesh{positions:vec![[0.0;3],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0],[1.0,0.0,1.0],[1.0,1.0,1.0],[0.0,1.0,1.0]],
   faces:vec![vec![0,3,2,1],vec![4,5,6,7],vec![0,1,5,4],vec![1,2,6,5],vec![2,3,7,6],vec![3,0,4,7]],..Default::default()};
  let mut d=MeshToVolumeModifierData::default();d.object=Some("Cube".into());d.voxel_amount=4;
  let g=mesh_to_volume(&d,&m).unwrap();assert!(g.density.iter().any(|&v|v==1.0));}}
