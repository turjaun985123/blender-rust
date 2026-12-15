//! Primitive add operators and procedural primitive geometry.
//! Original: `source/blender/editors/mesh/editmesh_add.cc` (754 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_add.cc";
pub const ORIGINAL_LINES: u32 = 754;
pub const STATUS: &str = "written-partial: BKE primitive generators (Suzanne/quad-sphere detail), object creation, UV/material assignment and RNA registration";

use std::f32::consts::PI;
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<[f32;3]>,pub faces:Vec<Vec<usize>>,
 pub uvs:Vec<[f32;2]>,pub face_sets:Vec<i32>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FillType{Nothing=0,Ngon=1,TriFan=2}
pub const FILL_TYPE_ITEMS:&[(i32,&str,&str,&str)]=&[
 (0,"NOTHING","Nothing","Don't fill at all"),
 (1,"NGON","N-Gon","Use n-gons"),
 (2,"TRIFAN","Triangle Fan","Use triangle fans")];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum QuadSphereMethod{EvenArea,EquiAngular}
pub const QUADSPHERE_METHOD_ITEMS:&[(&str,&str,&str)]=&[
 ("EVEN_AREA","Even Area","Distribute the area evenly between faces"),
 ("EQUI_ANGULAR","Equi-Angular","Distribute the angles evenly")];
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub props:&'static str}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"MESH_OT_primitive_plane_add",name:"Add Plane",
  description:"Construct a filled planar mesh with 4 vertices",
  props:"size; mesh props; generic (location/rotation/scale)"},
 OperatorDef{idname:"MESH_OT_primitive_cube_add",name:"Add Cube",
  description:"Construct a cube mesh that consists of six square faces",
  props:"subdivisions int 0..1000; size; mesh; generic"},
 OperatorDef{idname:"MESH_OT_primitive_circle_add",name:"Add Circle",
  description:"Construct a circle mesh",
  props:"vertices int=32 3..; radius; fill_type enum; mesh; generic"},
 OperatorDef{idname:"MESH_OT_primitive_cylinder_add",name:"Add Cylinder",
  description:"Construct a cylinder mesh",
  props:"vertices=32; radius; depth=2; end_fill_type=NGON; rings=1; fill_segments=1; mesh; generic"},
 OperatorDef{idname:"MESH_OT_primitive_cone_add",name:"Add Cone",
  description:"Construct a conic mesh",
  props:"vertices=32; radius1=1; radius2=0; depth=2; end_fill_type=NGON; rings=1; fill_segments=1; mesh; generic"},
 OperatorDef{idname:"MESH_OT_primitive_grid_add",name:"Add Grid",
  description:"Construct a subdivided plane mesh",
  props:"x_subdivisions=10; y_subdivisions=10; size; mesh; generic"},
 OperatorDef{idname:"MESH_OT_primitive_monkey_add",name:"Add Monkey",
  description:"Construct a Suzanne mesh",props:"size; mesh; generic"},
 OperatorDef{idname:"MESH_OT_primitive_quad_sphere_add",name:"Add Quad Sphere",
  description:"Construct a spherical mesh from a subdivided cube, consisting entirely of four-sided faces",
  props:"segments=4 1..500; method enum=EVEN_AREA; radius; mesh; generic"},
 OperatorDef{idname:"MESH_OT_primitive_uv_sphere_add",name:"Add UV Sphere",
  description:"Construct a spherical mesh with quad faces, except for triangle faces at the top and bottom",
  props:"segments=32; ring_count=16; radius; mesh; generic"},
 OperatorDef{idname:"MESH_OT_primitive_ico_sphere_add",name:"Add Ico Sphere",
  description:"Construct a spherical mesh that consists of equally sized triangles",
  props:"subdivisions=2 1..10; radius; mesh; generic"},
];
fn ring(n:usize,r:f32,z:f32,phase:f32)->Vec<[f32;3]>{
 (0..n).map(|i|{let a=phase+2.0*PI*i as f32/n as f32;
  [r*a.cos(),r*a.sin(),z]}).collect()}
fn cap_faces(base:usize,n:usize,fill:FillType,flip:bool,center:usize)
 ->Vec<Vec<usize>>{
 match fill{
  FillType::Nothing=>vec![],
  FillType::Ngon=>{let mut f:Vec<usize>=(0..n).map(|i|base+i).collect();
   if flip{f.reverse();}vec![f]}
  FillType::TriFan=>(0..n).map(|i|{
   let (a,b)=(base+i,base+(i+1)%n);
   if flip{vec![center,b,a]}else{vec![center,a,b]}}).collect(),
 }}
pub fn primitive_plane(size:f32)->Mesh{
 let h=size/2.0;
 Mesh{positions:vec![[-h,-h,0.],[h,-h,0.],[h,h,0.],[-h,h,0.]],
  faces:vec![vec![0,1,2,3]],
  uvs:vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]],face_sets:vec![0]}}
pub fn primitive_grid(x_sub:usize,y_sub:usize,size:f32)->Mesh{
 let mut m=Mesh::default();
 for y in 0..=y_sub{for x in 0..=x_sub{
  m.positions.push([-size/2.0+size*x as f32/x_sub.max(1) as f32,
                    -size/2.0+size*y as f32/y_sub.max(1) as f32,0.]);
  m.uvs.push([x as f32/x_sub.max(1) as f32,y as f32/y_sub.max(1) as f32]);}}
 let w=x_sub+1;
 for y in 0..y_sub{for x in 0..x_sub{
  let a=y*w+x;m.faces.push(vec![a,a+1,a+1+w,a+w]);m.face_sets.push(0);}}
 m}
pub fn primitive_cube(size:f32,subdivisions:usize)->Mesh{
 if subdivisions==0{
  let h=size/2.0;
  let p=vec![[-h,-h,-h],[h,-h,-h],[h,h,-h],[-h,h,-h],
             [-h,-h,h],[h,-h,h],[h,h,h],[-h,h,h]];
  let f=vec![vec![0,3,2,1],vec![4,5,6,7],vec![0,1,5,4],
             vec![1,2,6,5],vec![2,3,7,6],vec![3,0,4,7]];
  return Mesh{positions:p,faces:f,uvs:vec![],face_sets:vec![0;6]};}
 // Subdivided: build six grids and weld by rounded position key.
 let n=subdivisions+1;let h=size/2.0;let mut m=Mesh::default();
 let mut index=std::collections::HashMap::new();
 let mut vert=|m:&mut Mesh,p:[f32;3]|->usize{
  let key=( (p[0]*1e5) as i64,(p[1]*1e5) as i64,(p[2]*1e5) as i64);
  *index.entry(key).or_insert_with(||{m.positions.push(p);m.positions.len()-1})};
 for face in 0..6{
  let mut grid=vec![vec![0;n+1];n+1];
  for j in 0..=n{for i in 0..=n{
   let (u,v)=(-h+size*i as f32/n as f32,-h+size*j as f32/n as f32);
   let p=match face{0=>[u,v,-h],1=>[u,v,h],2=>[u,-h,v],
    3=>[u,h,v],4=>[-h,u,v],_=>[h,u,v]};
   grid[j][i]=vert(&mut m,p);}}
  for j in 0..n{for i in 0..n{
   m.faces.push(vec![grid[j][i],grid[j][i+1],grid[j+1][i+1],grid[j+1][i]]);
   m.face_sets.push(0);}}}
 m}
pub fn primitive_circle(vertices:usize,radius:f32,fill:FillType)->Mesh{
 let n=vertices.max(3);let mut m=Mesh{positions:ring(n,radius,0.0,0.0),
  ..Default::default()};
 m.positions.push([0.,0.,0.]);let center=n;
 m.faces=cap_faces(0,n,fill,false,center);
 if fill==FillType::Nothing{ // edge loop represented as degenerate faces omitted
  m.positions.pop();}
 m.face_sets=vec![0;m.faces.len()];m}
/// Cylinder/cone share construction; cone has differing end radii.
pub fn primitive_cylinder_cone(vertices:usize,r1:f32,r2:f32,depth:f32,
 fill:FillType,rings:usize)->Mesh{
 let n=vertices.max(3);let rings=rings.max(1);let mut m=Mesh::default();
 for r in 0..=rings{
  let t=r as f32/rings as f32;
  m.positions.extend(ring(n,r1+(r2-r1)*t,-depth/2.0+depth*t,0.0));}
 for r in 0..rings{for i in 0..n{
  let (a,b)=(r*n+i,r*n+(i+1)%n);
  m.faces.push(vec![a,b,b+n,a+n]);}}
 let bottom_center=m.positions.len();m.positions.push([0.,0.,-depth/2.0]);
 let top_center=m.positions.len();m.positions.push([0.,0.,depth/2.0]);
 m.faces.extend(cap_faces(0,n,fill,true,bottom_center));
 m.faces.extend(cap_faces(rings*n,n,fill,false,top_center));
 m.face_sets=vec![0;m.faces.len()];m}
pub fn primitive_uv_sphere(segments:usize,rings:usize,radius:f32)->Mesh{
 let seg=segments.max(3);let rings=rings.max(2);let mut m=Mesh::default();
 m.positions.push([0.,0.,radius]);
 for r in 1..rings{
  let phi=PI*r as f32/rings as f32;
  m.positions.extend(ring(seg,radius*phi.sin(),radius*phi.cos(),0.0));}
 let bottom=m.positions.len();m.positions.push([0.,0.,-radius]);
 for i in 0..seg{m.faces.push(vec![0,1+(i+1)%seg,1+i]);}
 for r in 0..rings-2{
  let (a0,b0)=(1+r*seg,1+(r+1)*seg);
  for i in 0..seg{let j=(i+1)%seg;
   m.faces.push(vec![a0+i,a0+j,b0+j,b0+i]);}}
 let last=1+(rings-2)*seg;
 for i in 0..seg{m.faces.push(vec![last+i,last+(i+1)%seg,bottom]);}
 m.face_sets=vec![0;m.faces.len()];m}
pub fn primitive_ico_sphere(subdivisions:usize,radius:f32)->Mesh{
 let t=(1.0+5.0f32.sqrt())/2.0;
 let mut verts:Vec<[f32;3]>=vec![
  [-1.,t,0.],[1.,t,0.],[-1.,-t,0.],[1.,-t,0.],[0.,-1.,t],[0.,1.,t],
  [0.,-1.,-t],[0.,1.,-t],[t,0.,-1.],[t,0.,1.],[-t,0.,-1.],[-t,0.,1.]];
 let mut faces:Vec<[usize;3]>=vec![
  [0,11,5],[0,5,1],[0,1,7],[0,7,10],[0,10,11],[1,5,9],[5,11,4],[11,10,2],
  [10,7,6],[7,1,8],[3,9,4],[3,4,2],[3,2,6],[3,6,8],[3,8,9],[4,9,5],
  [2,4,11],[6,2,10],[8,6,7],[9,8,1]];
 for _ in 0..subdivisions.min(6){
  let mut cache=std::collections::HashMap::new();
  let mut mid=|verts:&mut Vec<[f32;3]>,a:usize,b:usize|->usize{
   let key=(a.min(b),a.max(b));
   *cache.entry(key).or_insert_with(||{
    let (p,q)=(verts[a],verts[b]);
    verts.push([(p[0]+q[0])/2.,(p[1]+q[1])/2.,(p[2]+q[2])/2.]);
    verts.len()-1})};
  let mut next=Vec::new();
  for f in faces{
   let (a,b,c)=(mid(&mut verts,f[0],f[1]),mid(&mut verts,f[1],f[2]),
                mid(&mut verts,f[2],f[0]));
   next.extend([[f[0],a,c],[f[1],b,a],[f[2],c,b],[a,b,c]]);}
  faces=next;}
 for p in &mut verts{let l=(p[0]*p[0]+p[1]*p[1]+p[2]*p[2]).sqrt();
  for c in p.iter_mut(){*c*=radius/l;}}
 Mesh{positions:verts,faces:faces.iter().map(|f|f.to_vec()).collect(),
  uvs:vec![],face_sets:vec![0;faces.len()]}}
/// Quad sphere: subdivided cube projected to sphere (even-area warp omitted
/// in favour of plain projection; method recorded for caller).
pub fn primitive_quad_sphere(segments:usize,radius:f32,
 _method:QuadSphereMethod)->Mesh{
 let mut m=primitive_cube(2.0,segments.max(1)-1);
 for p in &mut m.positions{
  let l=(p[0]*p[0]+p[1]*p[1]+p[2]*p[2]).sqrt().max(1e-8);
  for c in p.iter_mut(){*c*=radius/l;}}
 m}
/// primitive_face_set_init: new sculpt face set id = max existing + 1.
pub fn primitive_face_set_init(existing:&Mesh,primitive:&mut Mesh){
 let next=existing.face_sets.iter().max().copied().unwrap_or(0)+1;
 primitive.face_sets=vec![next;primitive.faces.len()];}
pub fn mesh_uv_map_name_for_primitive(has_uv:bool)->Option<&'static str>{
 has_uv.then_some("UVMap")}
/// Join primitive into edit mesh: append with index offset.
pub fn mesh_join(target:&mut Mesh,primitive:Mesh){
 let off=target.positions.len();
 target.positions.extend(primitive.positions);
 target.uvs.extend(primitive.uvs);
 target.face_sets.extend(primitive.face_sets);
 for f in primitive.faces{
  target.faces.push(f.iter().map(|i|i+off).collect());}}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn primitives(){
  assert_eq!(primitive_cube(2.0,0).faces.len(),6);
  assert_eq!(primitive_plane(2.0).positions.len(),4);
  assert_eq!(primitive_circle(8,1.0,FillType::Ngon).faces.len(),1);
  assert_eq!(primitive_cylinder_cone(8,1.0,1.0,2.0,FillType::Ngon,1)
   .faces.len(),10);
  assert_eq!(primitive_ico_sphere(0,1.0).faces.len(),20);
  assert_eq!(primitive_ico_sphere(1,1.0).faces.len(),80);
  let s=primitive_uv_sphere(8,4,2.0);
  assert!(s.positions.iter().all(|p|
   ((p[0]*p[0]+p[1]*p[1]+p[2]*p[2]).sqrt()-2.0).abs()<1e-5));}
 #[test]fn join_offsets(){let mut a=primitive_plane(2.0);
  mesh_join(&mut a,primitive_plane(1.0));
  assert_eq!(a.faces[1],vec![4,5,6,7]);}
}
