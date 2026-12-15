//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_hair.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_hair.cc";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written-partial: pxr BasisCurves authoring, particle path cache access, material binding";


pub const PART_HAIR_BSPLINE:i32=1<<10;
pub type Mat4=[[f32;4];4];
pub fn identity4()->Mat4{let mut m=[[0.0;4];4];for i in 0..4{m[i][i]=1.0;}m}
pub fn invert4(m:&Mat4)->Option<Mat4>{
 let mut a=[[0.0f64;8];4];
 for i in 0..4{for j in 0..4{a[i][j]=m[i][j] as f64;}a[i][4+i]=1.0;}
 for col in 0..4{
  let piv=(col..4).max_by(|&x,&y|a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap())?;
  if a[piv][col].abs()<1e-12{return None;}
  a.swap(col,piv);let d=a[col][col];
  for j in 0..8{a[col][j]/=d;}
  for row in 0..4{if row!=col{let f=a[row][col];for j in 0..8{a[row][j]-=f*a[col][j];}}}
 }
 let mut o=[[0.0;4];4];for i in 0..4{for j in 0..4{o[i][j]=a[i][4+j] as f32;}}Some(o)}
pub fn transform_point(m:&Mat4,p:[f32;3])->[f32;3]{
 [m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],
  m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],
  m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]}
#[derive(Clone,Debug,Default)] pub struct ParticleSystem{
 pub flag:i32,pub has_cache:bool,pub strands:Vec<Vec<[f32;3]>>,
 pub color:[f32;3],pub material_slot:i32,pub has_settings:bool}
#[derive(Clone,Debug,Default,PartialEq)] pub struct UsdHairCurves{
 pub basis:String,pub curve_type:String,pub wrap:Option<String>,
 pub points:Vec<[f32;3]>,pub curve_vertex_counts:Vec<i32>,
 pub display_color:Option<[f32;3]>,pub material_binding:Option<String>}
#[derive(Clone,Debug,Default)] pub struct UsdHairWriter{pub usd_path:String}
impl UsdHairWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path}}
 pub fn check_is_animated()->bool{true}
 /// Strand points are world-space in the cache; undo the object transform
 /// so they sit correctly under the exported Xform.
 pub fn do_write(&self,psys:&ParticleSystem,object_to_world:&Mat4)->Option<UsdHairCurves>{
  if !psys.has_cache{return None;}
  let (basis,wrap)=if psys.flag&PART_HAIR_BSPLINE!=0{("bspline",None)}
   else{("catmullRom",Some("pinned".to_string()))};
  let inv=invert4(object_to_world).unwrap_or_else(identity4);
  let mut points=Vec::new();let mut counts=Vec::new();
  for strand in &psys.strands{
   counts.push(strand.len() as i32);
   for p in strand{points.push(transform_point(&inv,*p));}
  }
  Some(UsdHairCurves{basis:basis.into(),curve_type:"cubic".into(),wrap,points,
   curve_vertex_counts:counts,
   display_color:if psys.strands.is_empty(){None}else{Some(psys.color)},
   material_binding:None})}
 pub fn assign_material(&self,out:&mut UsdHairCurves,material:Option<&str>,export_materials:bool){
  if !export_materials{return;}
  if let Some(m)=material{out.material_binding=Some(m.to_string());}}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn strands(){let psys=ParticleSystem{has_cache:true,
   strands:vec![vec![[1.0,0.0,0.0],[2.0,0.0,0.0]]],color:[1.0,0.0,0.0],..Default::default()};
  let mut m=identity4();m[3][0]=1.0;
  let w=UsdHairWriter::new("/H".into());
  let out=w.do_write(&psys,&m).unwrap();
  assert_eq!(out.points[0],[0.0,0.0,0.0]);assert_eq!(out.curve_vertex_counts,vec![2]);
  assert_eq!(out.wrap.as_deref(),Some("pinned"));}
 #[test] fn no_cache(){let w=UsdHairWriter::new("/H".into());
  assert!(w.do_write(&ParticleSystem::default(),&identity4()).is_none());}}
