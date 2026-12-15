//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_laplaciandeform.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_laplaciandeform.cc";
pub const ORIGINAL_LINES: u32 = 894;
pub const STATUS: &str = "written-partial: dense direct solve instead of Eigen sparse least-squares; implicit delta rotation omitted";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"LaplacianDeform",name:"LaplacianDeform",struct_name:"LaplacianDeformModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_EDITMODE,icon:"ICON_MOD_MESHDEFORM",properties:&["iterations","vertex_group","invert_vertex_group","is_bind"],depends_on_time:false,has_deform:true,has_modify_mesh:false,has_panel:true};
pub const FLAG_BIND:i16=1<<0; pub const FLAG_INVERT_VGROUP:i16=1<<1;
pub const SYSTEM_NOT_CHANGE:i32=0; pub const SYSTEM_IS_DIFFERENT:i32=1;
pub const SYSTEM_ONLY_CHANGE_ANCHORS:i32=2; pub const SYSTEM_ONLY_CHANGE_GROUP:i32=3;
pub const SYSTEM_ONLY_CHANGE_MESH:i32=4; pub const SYSTEM_CHANGE_VERTEXES:i32=5;
pub const SYSTEM_CHANGE_EDGES:i32=6; pub const SYSTEM_CHANGE_NOT_VALID_GROUP:i32=7;
#[derive(Clone,Debug)] pub struct LaplacianDeformModifierData{pub anchor_grp_name:String,pub verts_num:i32,pub repeat:i32,pub vertexco:Vec<Vec3>,pub flag:i16}
impl Default for LaplacianDeformModifierData{fn default()->Self{Self{anchor_grp_name:String::new(),verts_num:0,repeat:1,vertexco:Vec::new(),flag:0}}}
pub fn is_disabled(d:&LaplacianDeformModifierData)->bool{d.anchor_grp_name.is_empty()}
/// Differential coordinates: co_i minus the mean of its neighbours.
pub fn differential_coordinates(mesh:&Mesh,positions:&[Vec3])->Vec<Vec3>{
 let nb=mesh.neighbours();
 (0..positions.len()).map(|i|{
  if nb[i].is_empty(){return[0.0;3];}
  let mut mean=[0.0f32;3];for &n in &nb[i]{mean=vadd(mean,positions[n]);}
  vsub(positions[i],vscale(mean,1.0/nb[i].len() as f32))}).collect()}
pub fn anchor_indices(d:&LaplacianDeformModifierData,mesh:&Mesh)->Vec<usize>{
 let group=mesh.group_index(&d.anchor_grp_name);
 match group{None=>Vec::new(),Some(g)=>(0..mesh.positions.len()).filter(|&i|{
  let w=mesh.weight(i,Some(g));
  if d.flag&FLAG_INVERT_VGROUP!=0{w<1.0}else{w>0.0}}).collect()}}
fn solve_dense(mut a:Vec<Vec<f64>>,mut b:Vec<[f64;3]>)->Option<Vec<[f64;3]>>{
 let n=b.len();if n==0{return Some(Vec::new());}
 for col in 0..n{
  let mut pivot=col;let mut best=a[col][col].abs();
  for r in col+1..n{if a[r][col].abs()>best{best=a[r][col].abs();pivot=r;}}
  if best<1e-12{return None;}
  a.swap(col,pivot);b.swap(col,pivot);
  let div=a[col][col];
  for r in 0..n{if r!=col{let f=a[r][col]/div;
   for c in col..n{a[r][c]-=f*a[col][c];}
   for k in 0..3{b[r][k]-=f*b[col][k];}}}}
 Some((0..n).map(|i|[b[i][0]/a[i][i],b[i][1]/a[i][i],b[i][2]/a[i][i]]).collect())}
/// Bind state: rest positions + deltas captured at bind time.
#[derive(Clone,Debug,Default)] pub struct LaplacianSystem{pub rest:Vec<Vec3>,pub delta:Vec<Vec3>,pub anchors:Vec<usize>,pub edges_num:usize,pub anchor_grp_name:String,pub has_solution:bool}
pub fn bind(d:&LaplacianDeformModifierData,mesh:&Mesh,positions:&[Vec3])->Option<LaplacianSystem>{
 let anchors=anchor_indices(d,mesh);
 if anchors.is_empty(){return None;}
 Some(LaplacianSystem{rest:positions.to_vec(),delta:differential_coordinates(mesh,positions),
  anchors,edges_num:mesh.edges.len(),anchor_grp_name:d.anchor_grp_name.clone(),has_solution:false})}
pub fn system_difference(sys:&LaplacianSystem,d:&LaplacianDeformModifierData,mesh:&Mesh,verts_num:usize)->i32{
 if verts_num!=sys.rest.len(){return SYSTEM_CHANGE_VERTEXES;}
 if mesh.edges.len()!=sys.edges_num{return SYSTEM_CHANGE_EDGES;}
 if d.anchor_grp_name!=sys.anchor_grp_name{return SYSTEM_ONLY_CHANGE_GROUP;}
 if anchor_indices(d,mesh)!=sys.anchors{return SYSTEM_ONLY_CHANGE_ANCHORS;}
 SYSTEM_NOT_CHANGE}
/// Solve x_i - mean(neighbours) = delta_i with anchors pinned to their
/// current (input) positions. Unbound or anchorless input is untouched.
pub fn deform_verts(d:&LaplacianDeformModifierData,mesh:&Mesh,sys:&LaplacianSystem,positions:&mut[Vec3])->bool{
 if d.flag&FLAG_BIND==0||sys.anchors.is_empty()||positions.len()!=sys.rest.len(){return false;}
 let n=positions.len();let nb=mesh.neighbours();
 let is_anchor:Vec<bool>=(0..n).map(|i|sys.anchors.contains(&i)).collect();
 let mut a=vec![vec![0.0f64;n];n];let mut b=vec![[0.0f64;3];n];
 for i in 0..n{
  if is_anchor[i]{a[i][i]=1.0;b[i]=[positions[i][0] as f64,positions[i][1] as f64,positions[i][2] as f64];}
  else{a[i][i]=1.0;
   if !nb[i].is_empty(){let w=1.0/nb[i].len() as f64;for &m in &nb[i]{a[i][m]-=w;}}
   b[i]=[sys.delta[i][0] as f64,sys.delta[i][1] as f64,sys.delta[i][2] as f64];}}
 match solve_dense(a,b){None=>false,Some(x)=>{
  for i in 0..n{positions[i]=[x[i][0] as f32,x[i][1] as f32,x[i][2] as f32];}true}}}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("laplacian_deform","LaplacianDeform",&["iterations","vertex_group","invert_vertex_group","is_bind"])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=LaplacianDeformModifierData::default();assert_eq!(d.repeat,1);assert!(is_disabled(&d));}
 #[test] fn anchors_pin_and_rest_restored(){
  let m=Mesh{positions:vec![[0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0]],edges:vec![[0,1],[1,2]],
   vertex_group_names:vec!["a".into()],deform:vec![vec![(0,1.0)],vec![],vec![(0,1.0)]],..Default::default()};
  let mut d=LaplacianDeformModifierData::default();d.anchor_grp_name="a".into();d.flag=FLAG_BIND;
  let sys=bind(&d,&m,&m.positions).unwrap();
  let mut p=m.positions.clone();p[2][1]=2.0;
  assert!(deform_verts(&d,&m,&sys,&mut p));
  assert_eq!(p[0],[0.0;3]);assert!((p[1][1]-1.0).abs()<1e-5);}}
