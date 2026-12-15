//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_curves.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_curves.cc";
pub const ORIGINAL_LINES: u32 = 742;
pub const STATUS: &str = "written-partial: pxr BasisCurves/NurbsCurves authoring, legacy curve conversion, generic attribute/UV primvar authoring, material binding";


pub const CURVE_TYPE_CATMULL_ROM:i8=0;
pub const CURVE_TYPE_POLY:i8=1;
pub const CURVE_TYPE_BEZIER:i8=2;
pub const CURVE_TYPE_NURBS:i8=3;
#[derive(Clone,Debug,Default)] pub struct CurvesGeometry{
 pub positions:Vec<[f32;3]>,pub offsets:Vec<usize>,pub curve_types:Vec<i8>,
 pub cyclic:Vec<bool>,pub radii:Vec<f32>,
 pub handle_left:Vec<[f32;3]>,pub handle_right:Vec<[f32;3]>,
 pub nurbs_orders:Vec<i8>,pub nurbs_weights:Vec<f32>,pub nurbs_knots_modes:Vec<i8>,
 pub custom_knots:Vec<f32>,pub custom_knot_offsets:Vec<usize>,
 pub velocities:Vec<[f32;3]>,pub material_indices:Vec<i32>}
impl CurvesGeometry{
 pub fn curves_num(&self)->usize{self.offsets.len().saturating_sub(1)}
 pub fn points_of(&self,curve:usize)->std::ops::Range<usize>{
  self.offsets[curve]..self.offsets[curve+1]}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct UsdCurves{
 pub prim_type:String,pub basis:String,pub curve_type:String,pub wrap:String,
 pub points:Vec<[f32;3]>,pub curve_vertex_counts:Vec<i32>,
 pub widths:Vec<f32>,pub widths_interpolation:String,
 pub knots:Vec<f64>,pub point_weights:Vec<f64>,pub orders:Vec<i32>,
 pub velocities:Vec<[f32;3]>,pub material_binding:Option<String>,
 pub subsets:Vec<(String,Vec<i32>)>}
pub fn define_basis_curves(basis:&str,cyclic:bool,cubic:bool)->UsdCurves{
 let mut out=UsdCurves{prim_type:"BasisCurves".into(),..Default::default()};
 if cubic{out.curve_type="cubic".into();out.basis=basis.to_string();}
 else{out.curve_type="linear".into();}
 out.wrap=if cyclic{"periodic".into()}
  else if basis=="catmullRom"{"pinned".into()}else{"nonperiodic".into()};
 out}
pub fn populate_curve_widths(curves:&CurvesGeometry)->Vec<f32>{
 curves.radii.iter().map(|r|r*2.0).collect()}
/// Width interpolation: vertex when one per control point, varying when
/// one per segment endpoint (segments+1, or segments when cyclic).
pub fn get_curve_width_interpolation(widths:&[f32],segments:&[i32],
 control_point_counts:&[i32],cyclic:bool)->Option<&'static str>{
 if widths.is_empty(){return None;}
 let accumulated:usize=control_point_counts.iter().map(|c|*c as usize).sum();
 if widths.len()==accumulated{return Some("vertex");}
 let expected:usize=segments.iter().map(|s|*s as usize).sum::<usize>()
  +if cyclic{0}else{segments.len()};
 if widths.len()==expected{return Some("varying");}
 None}
fn populate_verts(curves:&CurvesGeometry,cyclic:bool,cubic:bool)
 ->(Vec<[f32;3]>,Vec<i32>,Vec<i32>){
 let mut verts=Vec::new();let mut counts=Vec::new();let mut segments=Vec::new();
 for i in 0..curves.curves_num(){
  let range=curves.points_of(i);
  for p in range.clone(){verts.push(curves.positions[p]);}
  let tot=range.len() as i32;counts.push(tot);
  segments.push(if cyclic{tot}else if cubic{(tot-4)+1}else{tot-1});
 }
 (verts,counts,segments)}
fn populate_bezier_verts(curves:&CurvesGeometry,cyclic:bool)
 ->(Vec<[f32;3]>,Vec<i32>,Vec<i32>){
 const VSTEP:i32=3;
 let mut verts=Vec::new();let mut counts=Vec::new();let mut segments=Vec::new();
 for i in 0..curves.curves_num(){
  let range=curves.points_of(i);
  if range.is_empty(){counts.push(0);segments.push(0);continue;}
  let start=range.start;let last=range.end-1;let before=verts.len();
  for p in start..last{
   verts.push(curves.positions[p]);
   verts.push(curves.handle_right.get(p).copied().unwrap_or(curves.positions[p]));
   verts.push(curves.handle_left.get(p+1).copied().unwrap_or(curves.positions[p+1]));
  }
  verts.push(curves.positions[last]);
  if cyclic{
   verts.push(curves.handle_right.get(last).copied().unwrap_or(curves.positions[last]));
   verts.push(curves.handle_left.get(start).copied().unwrap_or(curves.positions[start]));
  }
  let tot=(verts.len()-before) as i32;counts.push(tot);
  segments.push(if cyclic{tot/VSTEP}else{((tot-4)/VSTEP)+1});
 }
 (verts,counts,segments)}
/// NURBS knot vector for the common modes: 0 = uniform endpoint-clamped
/// style generated from order/count; custom knots pass through.
pub fn nurbs_knots(points:usize,order:i32,cyclic:bool,custom:&[f32])->Vec<f64>{
 if !custom.is_empty(){return custom.iter().map(|k|*k as f64).collect();}
 let count=if cyclic{points+2*order as usize-1}else{points+order as usize};
 (0..count).map(|i|i as f64).collect()}
fn populate_nurbs(curves:&CurvesGeometry,cyclic:bool)
 ->(Vec<[f32;3]>,Vec<i32>,Vec<f32>,Vec<f64>,Vec<f64>,Vec<i32>){
 let mut verts=Vec::new();let mut counts=Vec::new();let mut widths=Vec::new();
 let mut knots=Vec::new();let mut weights=Vec::new();let mut orders=Vec::new();
 for i in 0..curves.curves_num(){
  let range=curves.points_of(i);
  let order=curves.nurbs_orders.get(i).copied().unwrap_or(4) as i32;
  orders.push(order);
  let mut tot=0i32;
  for p in range.clone(){
   verts.push(curves.positions[p]);tot+=1;
   widths.push(curves.radii.get(p).copied().unwrap_or(0.0)*2.0);
   if !curves.nurbs_weights.is_empty(){weights.push(curves.nurbs_weights.get(p).copied().unwrap_or(1.0) as f64);}
  }
  if cyclic{
   for p in range.start..range.start+(order as usize).saturating_sub(1).min(range.len()){
    verts.push(curves.positions[p]);tot+=1;
    widths.push(curves.radii.get(p).copied().unwrap_or(0.0)*2.0);
    if !curves.nurbs_weights.is_empty(){weights.push(curves.nurbs_weights.get(p).copied().unwrap_or(1.0) as f64);}
   }
  }
  counts.push(tot);
  let custom:Vec<f32>=if curves.custom_knot_offsets.len()>i+1{
   curves.custom_knots[curves.custom_knot_offsets[i]..curves.custom_knot_offsets[i+1]].to_vec()
  }else{vec![]};
  let mut ks=nurbs_knots(range.len(),order,cyclic,&custom);
  if ks.len()>=3{
   let n=ks.len();
   if cyclic{
    ks[0]=ks[1]-(ks[n-2]-ks[n-3]);
    ks[n-1]=ks[n-2]+(ks[2]-ks[1]);
   }else{ks[0]=ks[1];ks[n-1]=ks[n-2];}
  }
  knots.extend(ks);
 }
 (verts,counts,widths,knots,weights,orders)}
pub fn convert_domain_to_usd(domain:&str,is_bezier:bool)->Option<&'static str>{
 match domain{
  "Point"=>Some(if is_bezier{"varying"}else{"vertex"}),
  "Curve"=>Some("uniform"),_=>None}}
pub const EXCLUDED_ATTRS:[&str;15]=["position","radius","resolution","id","cyclic",
 "curve_type","normal_mode","handle_left","handle_right","handle_type_left",
 "handle_type_right","knots_mode","nurbs_order","nurbs_weight","velocity"];
pub fn is_excluded_attr(name:&str)->bool{EXCLUDED_ATTRS.contains(&name)}
#[derive(Clone,Debug)] pub struct UsdCurvesWriter{
 pub usd_path:String,pub first_frame_curve_type:i8,pub warnings:Vec<String>}
impl UsdCurvesWriter{
 pub fn new(usd_path:String)->Self{Self{usd_path,first_frame_curve_type:-1,warnings:vec![]}}
 pub fn curve_type_name(t:i8)->&'static str{match t{0=>"Catmull Rom",1=>"Poly",2=>"Bezier",3=>"NURBS",_=>"Unknown"}}
 /// Mixed types or mixed cyclic flags cannot export; curve type may not
 /// change between frames.
 pub fn do_write(&mut self,curves:&CurvesGeometry,object_type:&str,frame:f64)->Option<UsdCurves>{
  let default_type=match object_type{"CURVES"=>CURVE_TYPE_CATMULL_ROM,"CURVE"=>CURVE_TYPE_BEZIER,_=>return None};
  let mut type_counts=[0usize;4];
  for t in &curves.curve_types{if (0..4).contains(&(*t as usize)){type_counts[*t as usize]+=1;}}
  if type_counts.iter().filter(|c|**c>0).count()>1{
   self.warnings.push("Cannot export mixed curve types in the same Curves object".into());
   return None;}
  let cyclic_mixed=curves.cyclic.iter().any(|c|*c)&&curves.cyclic.iter().any(|c|!*c);
  if cyclic_mixed{
   self.warnings.push("Cannot export mixed cyclic and non-cyclic curves in the same Curves object".into());
   return None;}
  let fallback=if self.first_frame_curve_type==-1{default_type}else{self.first_frame_curve_type};
  let curve_type=if curves.curves_num()>0{curves.curve_types.first().copied().unwrap_or(fallback)}else{fallback};
  if self.first_frame_curve_type==-1{self.first_frame_curve_type=curve_type;}
  else if self.first_frame_curve_type!=curve_type{
   self.warnings.push(format!(
    "USD does not support animating curve types. The curve type changes from {} to {} on frame {}",
    Self::curve_type_name(self.first_frame_curve_type),Self::curve_type_name(curve_type),frame));
   return None;}
  let cyclic=curves.cyclic.first().copied().unwrap_or(false);
  let mut out=match curve_type{
   CURVE_TYPE_POLY=>{
    let mut o=define_basis_curves("",cyclic,false);
    let (v,c,s)=populate_verts(curves,cyclic,false);
    o.points=v;o.curve_vertex_counts=c.clone();o.widths=populate_curve_widths(curves);
    o.widths_interpolation=get_curve_width_interpolation(&o.widths,&s,&c,cyclic).unwrap_or("").into();o}
   CURVE_TYPE_CATMULL_ROM=>{
    let mut o=define_basis_curves("catmullRom",cyclic,true);
    let (v,c,s)=populate_verts(curves,cyclic,true);
    o.points=v;o.curve_vertex_counts=c.clone();o.widths=populate_curve_widths(curves);
    o.widths_interpolation=get_curve_width_interpolation(&o.widths,&s,&c,cyclic).unwrap_or("").into();o}
   CURVE_TYPE_BEZIER=>{
    let mut o=define_basis_curves("bezier",cyclic,true);
    let (v,c,s)=populate_bezier_verts(curves,cyclic);
    o.points=v;o.curve_vertex_counts=c.clone();o.widths=populate_curve_widths(curves);
    o.widths_interpolation=get_curve_width_interpolation(&o.widths,&s,&c,cyclic).unwrap_or("").into();o}
   CURVE_TYPE_NURBS=>{
    let (v,c,w,k,weights,orders)=populate_nurbs(curves,cyclic);
    UsdCurves{prim_type:"NurbsCurves".into(),points:v,curve_vertex_counts:c,widths:w,
     widths_interpolation:"vertex".into(),knots:k,point_weights:weights,orders,..Default::default()}}
   _=>return None,
  };
  if !curves.velocities.is_empty(){out.velocities=curves.velocities.clone();}
  Some(out)}
 pub fn assign_materials(&self,out:&mut UsdCurves,materials:&[Option<String>],
  export_materials:bool){
  if !export_materials||materials.is_empty(){return;}
  let mut bound:Option<String>=None;
  for m in materials.iter().flatten(){bound=Some(m.clone());}
  out.material_binding=bound;}
}
#[cfg(test)] mod tests{use super::*;
 fn curves(t:i8)->CurvesGeometry{CurvesGeometry{positions:vec![[0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0],[3.0,0.0,0.0]],
  offsets:vec![0,4],curve_types:vec![t],cyclic:vec![false],radii:vec![0.5;4],
  handle_left:vec![[0.0;3];4],handle_right:vec![[0.0;3];4],..Default::default()}}
 #[test] fn catmull_pinned(){let mut w=UsdCurvesWriter::new("/C".into());
  let out=w.do_write(&curves(CURVE_TYPE_CATMULL_ROM),"CURVES",1.0).unwrap();
  assert_eq!(out.wrap,"pinned");assert_eq!(out.widths,vec![1.0;4]);
  assert_eq!(out.widths_interpolation,"vertex");}
 #[test] fn bezier_verts(){let mut w=UsdCurvesWriter::new("/C".into());
  let out=w.do_write(&curves(CURVE_TYPE_BEZIER),"CURVES",1.0).unwrap();
  assert_eq!(out.curve_vertex_counts,vec![10]);}
 #[test] fn mixed_rejected(){let mut c=curves(CURVE_TYPE_POLY);
  c.offsets=vec![0,2,4];c.curve_types=vec![1,2];c.cyclic=vec![false,false];
  let mut w=UsdCurvesWriter::new("/C".into());assert!(w.do_write(&c,"CURVES",1.0).is_none());}
 #[test] fn type_change_rejected(){let mut w=UsdCurvesWriter::new("/C".into());
  assert!(w.do_write(&curves(CURVE_TYPE_POLY),"CURVES",1.0).is_some());
  assert!(w.do_write(&curves(CURVE_TYPE_BEZIER),"CURVES",2.0).is_none());}}
