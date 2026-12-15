//! Add-cube placement gizmo: initial placement, matrix property, operator.
//! Original: `source/blender/editors/mesh/editmesh_add_gizmo.cc` (415 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_add_gizmo.cc";
pub const ORIGINAL_LINES: u32 = 415;
pub const STATUS: &str = "written-partial: cage gizmo drawing/modal interaction, view raycasting and RNA registration";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn len(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.len();
  if l>1e-8{self.scale(1.0/l)}else{Self::default()}}}
pub type Mat4=[[f32;4];4]; // column-major like Blender
pub fn mat4_identity()->Mat4{let mut m=[[0.0;4];4];
 for i in 0..4{m[i][i]=1.0;}m}
pub fn mat4_from_basis_location(basis:[Vec3;3],loc:Vec3)->Mat4{
 [[basis[0].x,basis[0].y,basis[0].z,0.0],
  [basis[1].x,basis[1].y,basis[1].z,0.0],
  [basis[2].x,basis[2].y,basis[2].z,0.0],
  [loc.x,loc.y,loc.z,1.0]]}
pub fn mat4_location(m:&Mat4)->Vec3{Vec3::new(m[3][0],m[3][1],m[3][2])}
pub fn mat4_scale(m:&Mat4)->Vec3{
 Vec3::new(Vec3::new(m[0][0],m[0][1],m[0][2]).len(),
           Vec3::new(m[1][0],m[1][1],m[1][2]).len(),
           Vec3::new(m[2][0],m[2][1],m[2][2]).len())}
#[derive(Clone,Debug)]
pub struct GizmoPlacementGroup{
 pub cage_matrix:Mat4,pub has_cage:bool,
 pub op_idname:Option<&'static str>,
 pub draw_value:bool,
}
impl Default for GizmoPlacementGroup{fn default()->Self{
 Self{cage_matrix:mat4_identity(),has_cage:false,op_idname:None,
  draw_value:true}}}
#[derive(Clone,Copy,Debug)]
pub struct GizmoGroupDef{pub idname:&'static str,pub name:&'static str,
 pub flag:&'static str,pub space:&'static str,pub region:&'static str,
 pub poll:&'static str,pub setup:&'static str,pub draw_prepare:&'static str}
pub const MESH_GGT_ADD_BOUNDS:GizmoGroupDef=GizmoGroupDef{
 idname:"MESH_GGT_add_bounds",name:"Mesh Add Bounds",
 flag:"WM_GIZMOGROUPTYPE_3D",space:"SPACE_VIEW3D",region:"RGN_TYPE_WINDOW",
 poll:"gizmo_mesh_placement_poll",setup:"gizmo_mesh_placement_setup",
 draw_prepare:"gizmo_mesh_placement_draw_prepare"};
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub poll:&'static str,pub props:&'static str}
pub const OPERATOR:OperatorDef=OperatorDef{
 idname:"MESH_OT_primitive_cube_add_gizmo",name:"Add Cube",
 description:"Construct a cube mesh",poll:"ED_operator_editmesh_view3d",
 props:"mesh props; generic props; matrix float[4][4] hidden skip_save"};
pub const CAGE_GIZMO_TYPE:&str="GIZMO_GT_cage_3d";
/// calc_initial_placement_point_from_view: intersect view ray with the
/// placement plane (grid plane through cursor / origin), falling back to
/// a point at fixed depth along the ray.
pub fn calc_initial_placement_point_from_view(ray_origin:Vec3,ray_dir:Vec3,
 plane_co:Vec3,plane_no:Vec3)->Vec3{
 let denom=ray_dir.dot(plane_no);
 if denom.abs()>1e-8{
  let t=plane_co.add(ray_origin.scale(-1.0)).dot(plane_no)/denom;
  if t>0.0{return ray_origin.add(ray_dir.scale(t));}}
 ray_origin.add(ray_dir.normalized().scale(10.0))}
/// Initial cage: tiny 0.01-scaled offset, basis from view orientation,
/// location at placement point (modal-from-setup upstream).
pub fn gizmo_mesh_placement_modal_from_setup(view_basis:[Vec3;3],
 location:Vec3)->GizmoPlacementGroup{
 let mut g=GizmoPlacementGroup{has_cage:true,
  op_idname:Some(OPERATOR.idname),..Default::default()};
 g.cage_matrix=mat4_from_basis_location(view_basis,location);g}
pub fn cage_offset_matrix()->Mat4{
 let mut m=[[0.0;4];4];for i in 0..3{m[i][i]=0.01;}m[3][3]=1.0;m}
/// Poll: only while the add-cube-gizmo operator is the active redo op.
pub fn gizmo_mesh_placement_poll(op_idname:Option<&str>)->bool{
 op_idname==Some(OPERATOR.idname)}
/// Setup creates cage gizmo bound to the operator "matrix" property.
pub fn gizmo_mesh_placement_setup(op_idname:Option<&str>)
 ->Option<GizmoPlacementGroup>{
 if !gizmo_mesh_placement_poll(op_idname){return None;}
 Some(GizmoPlacementGroup{has_cage:true,op_idname:Some(OPERATOR.idname),
  ..Default::default()})}
/// Property get/set for the cage "matrix" target property.
pub fn gizmo_placement_prop_matrix_get(g:&GizmoPlacementGroup)->Mat4{
 g.cage_matrix}
pub fn gizmo_placement_prop_matrix_set(g:&mut GizmoPlacementGroup,m:Mat4){
 g.cage_matrix=m;gizmo_placement_exec(g);}
/// Exec: re-run operator with cage matrix -> cube bounds from matrix.
pub fn gizmo_placement_exec(g:&GizmoPlacementGroup)->(Vec3,Vec3){
 (mat4_location(&g.cage_matrix),mat4_scale(&g.cage_matrix))}
pub fn gizmo_mesh_placement_update_from_op(g:&mut GizmoPlacementGroup,m:Mat4){
 g.cage_matrix=m;}
pub fn gizmo_mesh_placement_draw_prepare(g:&GizmoPlacementGroup)->bool{
 g.has_cage&&g.draw_value}
/// Operator exec: unit cube transformed by matrix (8 corners, 6 faces).
pub fn add_primitive_cube_gizmo_exec(matrix:&Mat4)
 ->(Vec<Vec3>,Vec<[usize;4]>){
 let mut corners=Vec::new();
 for i in 0..8{
  let local=Vec3::new(if i&1==0{-0.5}else{0.5},
                      if i&2==0{-0.5}else{0.5},
                      if i&4==0{-0.5}else{0.5});
  let bx=Vec3::new(matrix[0][0],matrix[0][1],matrix[0][2]);
  let by=Vec3::new(matrix[1][0],matrix[1][1],matrix[1][2]);
  let bz=Vec3::new(matrix[2][0],matrix[2][1],matrix[2][2]);
  corners.push(mat4_location(matrix)
   .add(bx.scale(local.x)).add(by.scale(local.y)).add(bz.scale(local.z)));}
 let faces=vec![[0,2,3,1],[4,5,7,6],[0,1,5,4],[2,6,7,3],[0,4,6,2],[1,3,7,5]];
 (corners,faces)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn placement_and_cube(){
  let p=calc_initial_placement_point_from_view(
   Vec3::new(0.,0.,10.),Vec3::new(0.,0.,-1.),Vec3::default(),
   Vec3::new(0.,0.,1.));
  assert_eq!(p,Vec3::default());
  assert!(gizmo_mesh_placement_poll(Some(OPERATOR.idname)));
  assert!(!gizmo_mesh_placement_poll(Some("MESH_OT_bevel")));
  let m=mat4_from_basis_location(
   [Vec3::new(2.,0.,0.),Vec3::new(0.,2.,0.),Vec3::new(0.,0.,2.)],
   Vec3::new(1.,0.,0.));
  let (corners,faces)=add_primitive_cube_gizmo_exec(&m);
  assert_eq!(corners.len(),8);assert_eq!(faces.len(),6);
  assert_eq!(mat4_scale(&m),Vec3::new(2.,2.,2.));}
}
