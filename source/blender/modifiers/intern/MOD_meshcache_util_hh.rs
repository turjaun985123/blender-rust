//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_meshcache_util.hh` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_meshcache_util.hh";
pub const ORIGINAL_LINES: u32 = 68;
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

pub const TYPE_MDD:i8=1; pub const TYPE_PC2:i8=2;
pub const TIME_FRAME:i8=0; pub const TIME_SECONDS:i8=1; pub const TIME_FACTOR:i8=2;
pub const INTERP_NONE:i8=0; pub const INTERP_LINEAR:i8=1;
pub const FRAME_SNAP_EPS:f32=0.0001;
/// Frame index pair + blend factor for a fractional frame.
pub fn calc_range(frame:f32,interp:i8,frame_tot:i32)->([i32;2],f32){
 if frame_tot<=0{return([0,0],1.0);}
 if interp==INTERP_NONE{
  let i=(frame.round() as i32).clamp(0,frame_tot-1);return([i,i],1.0);}
 let tframe=frame.floor();let range=frame-tframe;
 let mut idx=[tframe as i32,tframe as i32];let mut factor=1.0f32;
 if range>FRAME_SNAP_EPS{idx[1]+=1;factor=range;}
 if idx[0]>=frame_tot||idx[1]>=frame_tot{idx=[frame_tot-1,frame_tot-1];factor=1.0;}
 else if idx[0]<0||idx[1]<0{idx=[0,0];factor=1.0;}
 (idx,factor)}
pub fn blend_frame(dst:&mut[Vec3],src:&[Vec3],factor:f32){
 for (d,s) in dst.iter_mut().zip(src.iter()){
  if factor>=1.0{*d=*s;}else{*d=vlerp(*d,*s,factor);}}}

// Header declarations over byte-slice stand-ins for FILE*.
#[derive(Clone,Debug,PartialEq)] pub struct CacheError(pub &'static str);
pub type CacheResult<T>=Result<T,CacheError>;
pub fn read_mdd_index(data:&[u8],verts_tot:usize,index:i32,factor:f32,dst:&mut[Vec3])->CacheResult<()>
{mdd::read_index(data,verts_tot,index,factor,dst)}
pub fn read_mdd_frame(data:&[u8],verts_tot:usize,interp:i8,frame:f32,dst:&mut[Vec3])->CacheResult<()>
{mdd::read_frame(data,verts_tot,interp,frame,dst)}
pub fn read_mdd_times(data:&[u8],verts_tot:usize,interp:i8,time:f32,fps:f32,time_mode:i8,dst:&mut[Vec3])->CacheResult<()>
{mdd::read_times(data,verts_tot,interp,time,fps,time_mode,dst)}
pub fn read_pc2_index(data:&[u8],verts_tot:usize,index:i32,factor:f32,dst:&mut[Vec3])->CacheResult<()>
{pc2::read_index(data,verts_tot,index,factor,dst)}
pub fn read_pc2_frame(data:&[u8],verts_tot:usize,interp:i8,frame:f32,dst:&mut[Vec3])->CacheResult<()>
{pc2::read_frame(data,verts_tot,interp,frame,dst)}
pub fn read_pc2_times(data:&[u8],verts_tot:usize,interp:i8,time:f32,fps:f32,time_mode:i8,dst:&mut[Vec3])->CacheResult<()>
{pc2::read_times(data,verts_tot,interp,time,fps,time_mode,dst)}
pub mod mdd{
 use super::*;
 // Minimal big-endian MDD reader (full version in MOD_meshcache_mdd).
 pub fn head(data:&[u8],verts_tot:usize)->CacheResult<(i32,usize)>{
  if data.len()<8{return Err(CacheError("Missing header"));}
  let frames=i32::from_be_bytes([data[0],data[1],data[2],data[3]]);
  let verts=i32::from_be_bytes([data[4],data[5],data[6],data[7]]);
  if verts as usize!=verts_tot{return Err(CacheError("Vertex count mismatch"));}
  if frames<=0{return Err(CacheError("Invalid frame total"));}
  Ok((frames,8+frames as usize*4))}
 pub fn read_index(data:&[u8],verts_tot:usize,index:i32,factor:f32,dst:&mut[Vec3])->CacheResult<()>{
  let(_,off)=head(data,verts_tot)?;
  let start=off+index.max(0) as usize*verts_tot*12;
  let mut src=Vec::new();
  for i in 0..verts_tot{let s=start+i*12;
   if s+12>data.len(){return Err(CacheError("Vertex coordinate read failed"));}
   src.push([0,1,2].map(|k|f32::from_be_bytes([data[s+k*4],data[s+k*4+1],data[s+k*4+2],data[s+k*4+3]])));}
  blend_frame(dst,&src,factor);Ok(())}
 pub fn read_frame(data:&[u8],verts_tot:usize,interp:i8,frame:f32,dst:&mut[Vec3])->CacheResult<()>{
  let(frames,_)=head(data,verts_tot)?;let(idx,factor)=calc_range(frame,interp,frames);
  read_index(data,verts_tot,idx[0],1.0,dst)?;
  if idx[1]!=idx[0]{read_index(data,verts_tot,idx[1],factor,dst)?;}Ok(())}
 pub fn read_times(data:&[u8],verts_tot:usize,interp:i8,time:f32,_fps:f32,time_mode:i8,dst:&mut[Vec3])->CacheResult<()>{
  let frame=match time_mode{TIME_FRAME=>time,
   TIME_FACTOR=>{let(frames,_)=head(data,verts_tot)?;time.clamp(0.0,1.0)*frames as f32}
   _=>{ // seconds: scan big-endian timestamps
    let(frames,_)=head(data,verts_tot)?;let mut prev=f32::MAX;let mut found=0.0f32;
    for i in 0..frames{let s=8+i as usize*4;
     if s+4>data.len(){return Err(CacheError("Timestamp read failed"));}
     let t=f32::from_be_bytes([data[s],data[s+1],data[s+2],data[s+3]]);
     if t>=time{found=if prev==f32::MAX{0.0}else if t-prev<=FRAME_SNAP_EPS{i as f32}
      else{(i-1) as f32+(time-prev)/(t-prev)};break;}
     prev=t;found=i as f32;}
    found}};
  read_frame(data,verts_tot,interp,frame,dst)}}
pub mod pc2{
 use super::*;
 // Minimal little-endian PC2 reader (full version in MOD_meshcache_pc2).
 pub fn head(data:&[u8],verts_tot:usize)->CacheResult<(i32,f32,f32)>{
  if data.len()<32{return Err(CacheError("Missing header"));}
  if &data[0..11]!=b"POINTCACHE2"{return Err(CacheError("Invalid header"));}
  let verts=i32::from_le_bytes([data[16],data[17],data[18],data[19]]);
  let start=f32::from_le_bytes([data[20],data[21],data[22],data[23]]);
  let sampling=f32::from_le_bytes([data[24],data[25],data[26],data[27]]);
  let frames=i32::from_le_bytes([data[28],data[29],data[30],data[31]]);
  if verts as usize!=verts_tot{return Err(CacheError("Vertex count mismatch"));}
  if frames<=0{return Err(CacheError("Invalid frame total"));}
  Ok((frames,start,sampling))}
 pub fn read_index(data:&[u8],verts_tot:usize,index:i32,factor:f32,dst:&mut[Vec3])->CacheResult<()>{
  head(data,verts_tot)?;
  let start=32+index.max(0) as usize*verts_tot*12;let mut src=Vec::new();
  for i in 0..verts_tot{let s=start+i*12;
   if s+12>data.len(){return Err(CacheError("Vertex coordinate read failed"));}
   src.push([0,1,2].map(|k|f32::from_le_bytes([data[s+k*4],data[s+k*4+1],data[s+k*4+2],data[s+k*4+3]])));}
  blend_frame(dst,&src,factor);Ok(())}
 pub fn read_frame(data:&[u8],verts_tot:usize,interp:i8,frame:f32,dst:&mut[Vec3])->CacheResult<()>{
  let(frames,_,_)=head(data,verts_tot)?;let(idx,factor)=calc_range(frame,interp,frames);
  read_index(data,verts_tot,idx[0],1.0,dst)?;
  if idx[1]!=idx[0]{read_index(data,verts_tot,idx[1],factor,dst)?;}Ok(())}
 pub fn read_times(data:&[u8],verts_tot:usize,interp:i8,time:f32,fps:f32,time_mode:i8,dst:&mut[Vec3])->CacheResult<()>{
  let frame=match time_mode{TIME_FRAME=>time,
   TIME_FACTOR=>{let(frames,_,_)=head(data,verts_tot)?;time.clamp(0.0,1.0)*frames as f32}
   _=>{let(frames,start,sampling)=head(data,verts_tot)?;
    (((time/fps)-start)/sampling).clamp(0.0,(frames-1) as f32)}};
  read_frame(data,verts_tot,interp,frame,dst)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn snap_eps(){assert_eq!(FRAME_SNAP_EPS,0.0001);}
 #[test] fn bad_headers(){let mut dst=vec![[0.0;3]];
  assert!(read_mdd_frame(&[],1,INTERP_LINEAR,0.0,&mut dst).is_err());
  assert!(read_pc2_frame(&[0u8;32],1,INTERP_LINEAR,0.0,&mut dst).is_err());}}
