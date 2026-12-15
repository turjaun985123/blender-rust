//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_ocean.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_ocean.cc";
pub const ORIGINAL_LINES: u32 = 709;
pub const STATUS: &str = "written-partial: FFT ocean simulation (WITH_OCEANSIM) replaced by analytic wave sum; bake/cache files not read or written";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Ocean",name:"Ocean",struct_name:"OceanModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE,icon:"ICON_MOD_OCEAN",properties:&["geometry_mode","resolution","viewport_resolution","spatial_size","wind_velocity","damping","smallest_wave","depth","wave_alignment","wave_direction","wave_scale","chop_amount","foam_coverage","time","spectrum","fetch_jonswap","sharpen_peak_jonswap","use_foam","use_spray","bake_start","bake_end","cache_path"],depends_on_time:false,has_deform:false,has_modify_mesh:true,has_panel:true};
// DNA spectrum / geometry mode (verified values).
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Spectrum{Phillips=0,PiersonMoskowitz=1,Jonswap=2,TexelMarsenArsloe=3}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GeometryMode{Generate=0,Displace=1,SimOnly=2}
#[derive(Clone,Debug)] pub struct OceanModifierData{pub resolution:i32,pub viewport_resolution:i32,pub spatial_size:i32,pub wind_velocity:f32,pub damp:f32,pub smallest_wave:f32,pub depth:f32,pub wave_alignment:f32,pub wave_direction:f32,pub wave_scale:f32,pub chop_amount:f32,pub foam_coverage:f32,pub time:f32,pub spectrum:Spectrum,pub fetch_jonswap:f32,pub sharpen_peak_jonswap:f32,pub bakestart:i32,pub bakeend:i32,pub cachepath:String,pub geometry_mode:GeometryMode,pub use_foam:bool,pub use_spray:bool,pub repeat_x:i32,pub repeat_y:i32}
impl Default for OceanModifierData{fn default()->Self{Self{resolution:7,viewport_resolution:7,spatial_size:50,wind_velocity:30.0,damp:0.5,smallest_wave:0.01,depth:200.0,wave_alignment:0.0,wave_direction:0.0,wave_scale:1.0,chop_amount:1.0,foam_coverage:0.0,time:1.0,spectrum:Spectrum::Phillips,fetch_jonswap:120.0,sharpen_peak_jonswap:0.0,bakestart:1,bakeend:250,cachepath:"cache_ocean".into(),geometry_mode:GeometryMode::Generate,use_foam:false,use_spray:false,repeat_x:1,repeat_y:1}}}
/// Grid resolution: upstream resolution r means 2^r verts per side.
pub fn grid_size(resolution:i32)->usize{1usize<<resolution.clamp(0,12)}
/// Analytic stand-in displacement: sum of directional waves whose
/// amplitude falls off with wavelength (Phillips-like), damped by
/// `damp`, chopped horizontally. Returns (displacement, foam factor).
pub fn sample_ocean(d:&OceanModifierData,x:f32,y:f32)->(Vec3,f32){
 let mut disp=[0.0f32;3];let mut foam=0.0f32;
 let base_dir=[d.wave_direction.cos(),d.wave_direction.sin()];
 for octave in 0..6{
  let k=std::f32::consts::TAU/(d.spatial_size as f32)*(1<<octave) as f32;
  if 1.0/k<d.smallest_wave{break;}
  let spread=(octave as f32)*0.7*(1.0-d.wave_alignment.clamp(0.0,1.0));
  let dir=[base_dir[0]*spread.cos()-base_dir[1]*spread.sin(),base_dir[0]*spread.sin()+base_dir[1]*spread.cos()];
  let amp=d.wave_scale*(d.wind_velocity/30.0)/(1.0+(octave as f32)*2.0)*(1.0-d.damp*0.5);
  let phase=k*(dir[0]*x+dir[1]*y)-d.time*(9.81*k).sqrt();
  disp[2]+=amp*phase.sin();
  disp[0]+=d.chop_amount*amp*dir[0]*phase.cos()*0.5;
  disp[1]+=d.chop_amount*amp*dir[1]*phase.cos()*0.5;
  foam+=(phase.cos().max(0.0))*amp;
 }
 (disp,(foam*d.foam_coverage).clamp(0.0,1.0))
}
/// Generate mode: build the displaced grid mesh with UVs. Displace mode:
/// move input verts by the sampled field. SimOnly: pass through.
pub fn modify_mesh(d:&OceanModifierData,mesh:&Mesh,use_render_params:bool)->Mesh{
 match d.geometry_mode{
  GeometryMode::SimOnly=>mesh.clone(),
  GeometryMode::Displace=>{let mut out=mesh.clone();
   for p in &mut out.positions{let (disp,_)=sample_ocean(d,p[0],p[1]);*p=vadd(*p,disp);}out}
  GeometryMode::Generate=>{
   let res=if use_render_params{d.resolution}else{d.viewport_resolution};
   let n=grid_size(res);let size=d.spatial_size as f32;
   let mut out=Mesh::default();
   for j in 0..n{for i in 0..n{
    let x=(i as f32/(n-1).max(1) as f32-0.5)*size;
    let y=(j as f32/(n-1).max(1) as f32-0.5)*size;
    let (disp,_)=sample_ocean(d,x,y);
    out.positions.push([x+disp[0],y+disp[1],disp[2]]);
   }}
   for j in 0..n-1{for i in 0..n-1{let a=j*n+i;out.faces.push(vec![a,a+1,a+1+n,a+n]);}}
   out.rebuild_edges();out
  }
 }
}
pub fn panel_plan()->Vec<PanelPlan>{let mut p=panel("ocean","Ocean",&["geometry_mode","resolution","viewport_resolution","spatial_size","time"]);
 p.children.push(panel("waves","Waves",&["wind_velocity","damping","smallest_wave","depth","wave_alignment","wave_direction","wave_scale","chop_amount"]));
 p.children.push(panel("foam","Foam",&["use_foam","foam_coverage"]));
 p.children.push(panel("spray","Spray",&["use_spray"]));
 p.children.push(panel("spectrum","Spectrum",&["spectrum","fetch_jonswap","sharpen_peak_jonswap"]));
 p.children.push(panel("bake","Bake",&["bake_start","bake_end","cache_path"]));vec![p]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=OceanModifierData::default();assert_eq!(d.resolution,7);assert_eq!(d.spatial_size,50);assert_eq!(grid_size(7),128);}
 #[test] fn generate_grid(){let mut d=OceanModifierData::default();d.viewport_resolution=2;
  let m=modify_mesh(&d,&Mesh::default(),false);assert_eq!(m.positions.len(),16);assert_eq!(m.faces.len(),9);}}
