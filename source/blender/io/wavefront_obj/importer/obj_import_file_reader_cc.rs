//! Rust equivalent of upstream `source/blender/io/wavefront_obj/importer/obj_import_file_reader.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/importer/obj_import_file_reader.cc";
pub const ORIGINAL_LINES: u32 = 977;
pub const STATUS: &str = "written-partial: mmap/file IO omitted; OBJ and MTL text parsing implemented as pure functions";

use std::collections::BTreeMap;
pub type Vec3=[f32;3]; pub type Vec2=[f32;2];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct GlobalVertices{pub vertices:Vec<Vec3>,pub uv_vertices:Vec<Vec2>,pub vert_normals:Vec<Vec3>,
 pub vertex_colors:Vec<Vec3>,pub vertex_weights:Vec<f32>,pub mrgb_block:Vec<Vec3>}
impl GlobalVertices{
 pub fn set_vertex_color(&mut self,index:usize,color:Vec3){
  if index>=self.vertex_colors.len(){self.vertex_colors.resize(index+1,[-1.;3]);}self.vertex_colors[index]=color;}
 pub fn has_vertex_color(&self,index:usize)->bool{index<self.vertex_colors.len()&&self.vertex_colors[index][0]>=0.}
 pub fn flush_mrgb_block(&mut self){if self.mrgb_block.is_empty(){return;}
  let start=self.vertices.len().saturating_sub(self.mrgb_block.len());
  if start==0{self.vertex_colors=std::mem::take(&mut self.mrgb_block);}
  else{self.vertex_colors.resize(start,[-1.;3]);let b=std::mem::take(&mut self.mrgb_block);self.vertex_colors.extend(b);}}}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct FaceCorner{pub vert_index:i32,pub uv_vert_index:i32,pub vertex_normal_index:i32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct FaceElem{pub vertex_group_index:i32,pub material_index:i32,pub shaded_smooth:bool,pub start_index:i64,pub corner_count:i64}
impl Default for FaceElem{fn default()->Self{Self{vertex_group_index:-1,material_index:-1,shaded_smooth:false,start_index:0,corner_count:0}}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct NurbsElement{pub group:String,pub degree:i32,pub range:Vec2,pub curv_indices:Vec<i32>,pub parm:Vec<f32>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum GeometryType{Mesh,Curve}
#[derive(Clone,Debug,PartialEq)]
pub struct Geometry{pub geom_type:GeometryType,pub name:String,pub group_order:Vec<String>,
 pub material_order:Vec<String>,pub vertices:std::collections::BTreeSet<i32>,pub edges:Vec<[i32;2]>,
 pub face_corners:Vec<FaceCorner>,pub face_elements:Vec<FaceElem>,pub has_invalid_faces:bool,
 pub has_vertex_groups:bool,pub nurbs:NurbsElement}
impl Geometry{fn new(name:&str)->Self{Self{geom_type:GeometryType::Mesh,name:name.into(),group_order:Vec::new(),
 material_order:Vec::new(),vertices:Default::default(),edges:Vec::new(),face_corners:Vec::new(),
 face_elements:Vec::new(),has_invalid_faces:false,has_vertex_groups:false,
 nurbs:NurbsElement{group:String::new(),degree:0,range:[0.,1.],curv_indices:Vec::new(),parm:Vec::new()}}}
 fn group_index(&mut self,name:&str)->i32{match self.group_order.iter().position(|g|g==name){
  Some(i)=>i as i32,None=>{self.group_order.push(name.into());(self.group_order.len()-1)as i32}}}
 fn material_index(&mut self,name:&str)->i32{match self.material_order.iter().position(|g|g==name){
  Some(i)=>i as i32,None=>{self.material_order.push(name.into());(self.material_order.len()-1)as i32}}}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct ParseResult{pub geometries:Vec<Geometry>,pub global:GlobalVertices,pub mtl_libraries:Vec<String>}
fn floats(s:&str)->Vec<f32>{s.split_whitespace().filter_map(|t|t.parse().ok()).collect()}
/// OBJ indices are 1-based; negative counts back from the latest element.
pub fn parse_vertex_index(token:&str,count:usize)->Option<i32>{
 let v:i32=token.parse().ok()?;
 if v>0{Some(v-1)}else if v<0{Some(count as i32+v)}else{None}}
pub fn parse_face_corner(token:&str,g:&GlobalVertices)->Option<FaceCorner>{
 let mut parts=token.split('/');
 let v=parse_vertex_index(parts.next()?,g.vertices.len())?;
 let uv=match parts.next(){Some("")|None=>-1,Some(t)=>parse_vertex_index(t,g.uv_vertices.len()).unwrap_or(-1)};
 let n=match parts.next(){Some("")|None=>-1,Some(t)=>parse_vertex_index(t,g.vert_normals.len()).unwrap_or(-1)};
 Some(FaceCorner{vert_index:v,uv_vert_index:uv,vertex_normal_index:n})}
pub fn parse_smooth_group(rest:&str)->bool{
 let t=rest.trim();!(t=="0"||t.starts_with("off")||t.starts_with("null"))}
/// Parse OBJ text. `split_objects`/`split_groups` start a new geometry on
/// `o`/`g` lines (groups always recorded for vertex-group import).
pub fn parse_obj(text:&str,split_objects:bool,split_groups:bool,default_name:&str)->ParseResult{
 let mut result=ParseResult::default();
 let mut current=Geometry::new(default_name);
 let mut smooth=false;let mut group_name=String::new();let mut material_name:Option<String>=None;
 let mut started=false;
 let mut push_current=|result:&mut ParseResult,current:&mut Geometry,started:&mut bool|{
  if *started||!current.face_elements.is_empty()||!current.edges.is_empty()||!current.nurbs.curv_indices.is_empty(){
   let name=current.name.clone();result.geometries.push(std::mem::replace(current,Geometry::new(&name)));}
  *started=false;};
 for raw in text.lines(){
  let line=raw.trim();if line.is_empty(){continue;}
  let (keyword,rest)=match line.split_once(char::is_whitespace){Some((k,r))=>(k,r.trim()),None=>(line,"")};
  match keyword{
   "v"=>{let f=floats(rest);if f.len()>=3{result.global.vertices.push([f[0],f[1],f[2]]);
     if f.len()>=6{let idx=result.global.vertices.len()-1;result.global.set_vertex_color(idx,[f[3],f[4],f[5]]);}}}
   "vn"=>{let f=floats(rest);if f.len()>=3{result.global.vert_normals.push([f[0],f[1],f[2]]);}}
   "vt"=>{let f=floats(rest);if f.len()>=2{result.global.uv_vertices.push([f[0],f[1]]);}}
   "#MRGB"=>{ // hex-packed vertex colors, 8 hex digits per vertex (AARRGGBB-ish blocks)
     for chunk in rest.split_whitespace(){if chunk.len()>=6{
      let parse=|s:&str|u8::from_str_radix(s,16).unwrap_or(0)as f32/255.;
      let h=chunk.trim_start_matches('#');
      if h.len()>=8{result.global.mrgb_block.push([parse(&h[2..4]),parse(&h[4..6]),parse(&h[6..8])]);}}}}
   "f"=>{started=true;let corners:Vec<FaceCorner>=rest.split_whitespace()
      .filter_map(|t|parse_face_corner(t,&result.global)).collect();
     if corners.len()<3{current.has_invalid_faces=true;continue;}
     let start=current.face_corners.len()as i64;
     for c in &corners{current.vertices.insert(c.vert_index);}
     let group_idx=if group_name.is_empty(){-1}else{current.has_vertex_groups=true;current.group_index(&group_name)};
     let mat_idx=match &material_name{Some(m)=>current.material_index(m),None=>-1};
     current.face_elements.push(FaceElem{vertex_group_index:group_idx,material_index:mat_idx,
      shaded_smooth:smooth,start_index:start,corner_count:corners.len()as i64});
     current.face_corners.extend(corners);}
   "l"=>{started=true;let idx:Vec<i32>=rest.split_whitespace()
      .filter_map(|t|parse_vertex_index(t.split('/').next().unwrap_or(t),result.global.vertices.len())).collect();
     for w in idx.windows(2){current.edges.push([w[0],w[1]]);current.vertices.insert(w[0]);current.vertices.insert(w[1]);}}
   "o"=>{if split_objects{push_current(&mut result,&mut current,&mut started);}
     if !rest.is_empty(){current.name=rest.to_string();}started=true;}
   "g"=>{group_name=rest.to_string();
     if split_groups{push_current(&mut result,&mut current,&mut started);
      if !rest.is_empty(){current.name=rest.to_string();}}
     current.nurbs.group=rest.to_string();started=true;}
   "s"=>{smooth=parse_smooth_group(rest);}
   "usemtl"=>{material_name=if rest.is_empty(){None}else{Some(rest.to_string())};}
   "mtllib"=>{if !rest.is_empty(){result.mtl_libraries.push(rest.to_string());}}
   "cstype"=>{current.geom_type=GeometryType::Curve;}
   "deg"=>{current.nurbs.degree=rest.split_whitespace().next().and_then(|t|t.parse().ok()).unwrap_or(0);}
   "curv"=>{started=true;current.geom_type=GeometryType::Curve;let toks:Vec<&str>=rest.split_whitespace().collect();
     if toks.len()>=2{current.nurbs.range=[toks[0].parse().unwrap_or(0.),toks[1].parse().unwrap_or(1.)];}
     for t in toks.iter().skip(2){if let Some(i)=parse_vertex_index(t,result.global.vertices.len()){
      current.nurbs.curv_indices.push(i);current.vertices.insert(i);}}}
   "parm"=>{let f=floats(rest.trim_start_matches('u').trim());current.nurbs.parm.extend(f);}
   "end"=>{}
   _=>{}}}
 result.global.flush_mrgb_block();
 // Geometries with no faces use all vertices (point-cloud style files).
 push_current(&mut result,&mut current,&mut started);
 if result.geometries.is_empty(){let mut g=Geometry::new(default_name);
  g.vertices=(0..result.global.vertices.len()as i32).collect();result.geometries.push(g);}
 result}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct MtlTexMap{pub translation:Vec3,pub scale:Vec3,pub projection_type:i32,pub image_path:String,pub mtl_dir_path:String}
impl MtlTexMap{pub fn is_valid(&self)->bool{!self.image_path.is_empty()}}
#[derive(Clone,Debug,PartialEq)]
pub struct MtlMaterial{pub name:String,pub spec_exponent:f32,pub ambient_color:Vec3,pub color:Vec3,pub spec_color:Vec3,
 pub emission_color:Vec3,pub ior:f32,pub alpha:f32,pub transmit_color:Vec3,pub roughness:f32,pub metallic:f32,
 pub sheen:f32,pub cc_thickness:f32,pub cc_roughness:f32,pub aniso:f32,pub aniso_rot:f32,pub illum_mode:i32,
 pub texture_maps:Vec<MtlTexMap>,pub normal_strength:f32}
impl Default for MtlMaterial{fn default()->Self{Self{name:String::new(),spec_exponent:-1.,ambient_color:[-1.;3],color:[-1.;3],
 spec_color:[-1.;3],emission_color:[-1.;3],ior:-1.,alpha:-1.,transmit_color:[-1.;3],roughness:-1.,metallic:-1.,
 sheen:-1.,cc_thickness:-1.,cc_roughness:-1.,aniso:-1.,aniso_rot:-1.,illum_mode:-1,
 texture_maps:vec![MtlTexMap{translation:[0.;3],scale:[1.;3],projection_type:0,image_path:String::new(),mtl_dir_path:String::new()};10],normal_strength:-1.}}}
pub fn mtl_keyword_to_tex_type(keyword:&str)->Option<usize>{match keyword{
 "map_Kd"=>Some(0),"map_Pm"=>Some(1),"map_Ks"=>Some(2),"map_Ns"=>Some(3),"map_Pr"=>Some(4),
 "map_Ps"=>Some(5),"refl"|"map_refl"=>Some(6),"map_Ke"=>Some(7),"map_d"=>Some(8),
 "bump"|"map_Bump"|"map_bump"=>Some(9),_=>None}}
/// Parse a texture-map line: options (-o/-s/-bm/-type sphere) then path.
pub fn parse_texture_map(rest:&str,mtl_dir:&str)->(MtlTexMap,f32){
 let mut map=MtlTexMap{translation:[0.;3],scale:[1.;3],projection_type:0,image_path:String::new(),mtl_dir_path:mtl_dir.into()};
 let mut bump=-1f32;let toks:Vec<&str>=rest.split_whitespace().collect();let mut i=0;let mut path_parts:Vec<&str>=Vec::new();
 while i<toks.len(){match toks[i]{
  "-o"|"-s"=>{let target=if toks[i]=="-o"{&mut map.translation}else{&mut map.scale};
    for k in 0..3{if let Some(v)=toks.get(i+1+k).and_then(|t|t.parse().ok()){target[k]=v;}}i+=4;}
  "-bm"=>{bump=toks.get(i+1).and_then(|t|t.parse().ok()).unwrap_or(-1.);i+=2;}
  "-type"=>{if toks.get(i+1).map(|t|t.starts_with("sphere")).unwrap_or(false){map.projection_type=2;}i+=2;}
  "-mm"|"-clamp"|"-blendu"|"-blendv"|"-imfchan"|"-texres"=>{i+=2;}
  _=>{path_parts.extend_from_slice(&toks[i..]);break;}}}
 let mut path=path_parts.join(" ");
 if path.len()>2&&path.starts_with('"')&&path.ends_with('"'){path=path[1..path.len()-1].to_string();}
 map.image_path=path;(map,bump)}
pub fn parse_mtl(text:&str,mtl_dir:&str)->BTreeMap<String,MtlMaterial>{
 let mut materials:BTreeMap<String,MtlMaterial>=BTreeMap::new();
 let mut current:Option<MtlMaterial>=None;
 let mut flush=|materials:&mut BTreeMap<String,MtlMaterial>,current:&mut Option<MtlMaterial>|{
  if let Some(m)=current.take(){if !m.name.is_empty(){materials.insert(m.name.clone(),m);}}};
 for raw in text.lines(){let line=raw.trim();if line.is_empty()||line.starts_with('#'){continue;}
  let (keyword,rest)=match line.split_once(char::is_whitespace){Some((k,r))=>(k,r.trim()),None=>(line,"")};
  if keyword=="newmtl"{flush(&mut materials,&mut current);
   current=Some(MtlMaterial{name:rest.to_string(),..Default::default()});continue;}
  let Some(m)=current.as_mut()else{continue};
  let f=floats(rest);let v3=|f:&[f32]|if f.len()>=3{[f[0],f[1],f[2]]}else{[-1.;3]};
  match keyword{
   "Ns"=>m.spec_exponent=f.first().copied().unwrap_or(-1.),
   "Ka"=>m.ambient_color=v3(&f),"Kd"=>m.color=v3(&f),"Ks"=>m.spec_color=v3(&f),"Ke"=>m.emission_color=v3(&f),
   "Ni"=>m.ior=f.first().copied().unwrap_or(-1.),
   "d"=>m.alpha=f.first().copied().unwrap_or(-1.),
   "Tr"=>m.alpha=1.0-f.first().copied().unwrap_or(0.),
   "illum"=>m.illum_mode=rest.parse().unwrap_or(-1),
   "Pr"=>m.roughness=f.first().copied().unwrap_or(-1.),
   "Pm"=>m.metallic=f.first().copied().unwrap_or(-1.),
   "Ps"=>m.sheen=f.first().copied().unwrap_or(-1.),
   "Pc"=>m.cc_thickness=f.first().copied().unwrap_or(-1.),
   "Pcr"=>m.cc_roughness=f.first().copied().unwrap_or(-1.),
   "aniso"=>m.aniso=f.first().copied().unwrap_or(-1.),
   "anisor"=>m.aniso_rot=f.first().copied().unwrap_or(-1.),
   "Kt"|"Tf"=>m.transmit_color=v3(&f),
   _=>{if let Some(key)=mtl_keyword_to_tex_type(keyword){
     let (map,bump)=parse_texture_map(rest,mtl_dir);m.texture_maps[key]=map;
     if bump>=0.{m.normal_strength=bump;}}}}}
 flush(&mut materials,&mut current);materials}
#[cfg(test)]mod tests{use super::*;
#[test]fn parse_mesh(){let r=parse_obj("mtllib a.mtl\no Cube\nv 0 0 0\nv 1 0 0\nv 1 1 0\nvt 0 0\nvn 0 0 1\nusemtl Mat\ns 1\nf 1/1/1 2/1/1 3/1/1\n",true,false,"x");
 assert_eq!(r.mtl_libraries,vec!["a.mtl"]);assert_eq!(r.geometries.len(),1);
 let g=&r.geometries[0];assert_eq!(g.name,"Cube");assert_eq!(g.face_elements.len(),1);
 assert!(g.face_elements[0].shaded_smooth);assert_eq!(g.material_order,vec!["Mat"]);}
#[test]fn negative_indices(){assert_eq!(parse_vertex_index("-1",3),Some(2));assert_eq!(parse_vertex_index("1",3),Some(0));assert_eq!(parse_vertex_index("0",3),None);}
#[test]fn split_objects(){let r=parse_obj("o A\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\no B\nf 1 3 2\n",true,false,"x");assert_eq!(r.geometries.len(),2);}
#[test]fn parse_material(){let ms=parse_mtl("newmtl Mat\nKd 1 0 0\nNs 100\nillum 2\nmap_Kd -s 2 2 1 tex.png\n","/tmp");
 let m=&ms["Mat"];assert_eq!(m.color,[1.,0.,0.]);assert_eq!(m.spec_exponent,100.);
 assert_eq!(m.texture_maps[0].image_path,"tex.png");assert_eq!(m.texture_maps[0].scale,[2.,2.,1.]);}
#[test]fn curve_parse(){let r=parse_obj("v 0 0 0\nv 1 0 0\nv 2 0 0\ncstype bspline\ndeg 2\ncurv 0 1 1 2 3\nparm u 0 0 1 1\nend\n",true,false,"c");
 assert_eq!(r.geometries[0].geom_type,GeometryType::Curve);assert_eq!(r.geometries[0].nurbs.degree,2);
 assert_eq!(r.geometries[0].nurbs.parm.len(),4);}
}
