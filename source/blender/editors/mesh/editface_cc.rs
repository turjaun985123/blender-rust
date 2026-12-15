//! Paint-face/paint-vertex selection: hide/reveal, linked, loop, more/less, minmax.
//! Original: `source/blender/editors/mesh/editface.cc` (1316 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editface.cc";
pub const ORIGINAL_LINES: u32 = 1316;
pub const STATUS: &str = "written-partial: depsgraph/tagging, mouse picking/raycast, UV and sculpt face-set flushing, RNA registration";

use std::collections::VecDeque;
#[derive(Clone,Debug,Default)]
pub struct Mesh{
 pub positions:Vec<[f32;3]>,
 pub edges:Vec<[usize;2]>,
 pub faces:Vec<Vec<usize>>,          // vertex indices per polygon
 pub face_edges:Vec<Vec<usize>>,     // edge indices per polygon
 pub vert_select:Vec<bool>,pub edge_select:Vec<bool>,pub face_select:Vec<bool>,
 pub vert_hide:Vec<bool>,pub face_hide:Vec<bool>,
 pub face_set:Vec<i32>,
}
impl Mesh{
 fn ensure(&mut self){
  let (nv,ne,nf)=(self.positions.len(),self.edges.len(),self.faces.len());
  for v in [&mut self.vert_select,&mut self.vert_hide]{v.resize(nv,false);}
  self.edge_select.resize(ne,false);
  for v in [&mut self.face_select,&mut self.face_hide]{v.resize(nf,false);}
  self.face_set.resize(nf,0);
 }
 /// Faces sharing an edge with face `f`.
 pub fn face_neighbors(&self,f:usize)->Vec<usize>{
  let mut out=Vec::new();
  if let Some(fe)=self.face_edges.get(f){
   for (g,ge) in self.face_edges.iter().enumerate(){
    if g!=f&&ge.iter().any(|e|fe.contains(e)){out.push(g);}}}
  out}
 pub fn vert_neighbors(&self,v:usize)->Vec<usize>{
  let mut out=Vec::new();
  for e in &self.edges{
   if e[0]==v{out.push(e[1]);}else if e[1]==v{out.push(e[0]);}}
  out}
}
/// paintface_flush_flags: face selection implies its verts/edges selected
/// (only when all faces around them are selected upstream; here the
/// flush propagates face->edge/vert and clears orphaned selections).
pub fn paintface_flush_flags(mesh:&mut Mesh){
 mesh.ensure();
 for e in mesh.edge_select.iter_mut(){*e=false;}
 for v in mesh.vert_select.iter_mut(){*v=false;}
 for (f,face) in mesh.faces.iter().enumerate(){
  if mesh.face_select[f]&&!mesh.face_hide[f]{
   for &v in face{if v<mesh.vert_select.len(){mesh.vert_select[v]=true;}}
   if let Some(fe)=mesh.face_edges.get(f){
    for &e in fe{if e<mesh.edge_select.len(){mesh.edge_select[e]=true;}}}
  }}}
pub fn paintvert_flush_flags(mesh:&mut Mesh){
 mesh.ensure();
 for (e,edge) in mesh.edges.iter().enumerate(){
  mesh.edge_select[e]=edge.iter().all(|&v|mesh.vert_select.get(v).copied().unwrap_or(false));}
 for (f,face) in mesh.faces.iter().enumerate(){
  mesh.face_select[f]=!face.is_empty()&&face.iter()
   .all(|&v|mesh.vert_select.get(v).copied().unwrap_or(false));}}
/// paintface_hide / reveal.
pub fn paintface_hide(mesh:&mut Mesh,unselected:bool){
 mesh.ensure();
 for f in 0..mesh.faces.len(){
  if mesh.face_select[f]!=unselected{mesh.face_hide[f]=true;}}}
pub fn paintface_reveal(mesh:&mut Mesh,select:bool){
 mesh.ensure();
 for f in 0..mesh.faces.len(){
  if mesh.face_hide[f]{mesh.face_hide[f]=false;
   if select{mesh.face_select[f]=true;}}}}
pub fn paintvert_hide(mesh:&mut Mesh,unselected:bool){
 mesh.ensure();
 for v in 0..mesh.positions.len(){
  if mesh.vert_select[v]!=unselected{mesh.vert_hide[v]=true;}}}
pub fn paintvert_reveal(mesh:&mut Mesh,select:bool){
 mesh.ensure();
 for v in 0..mesh.positions.len(){
  if mesh.vert_hide[v]{mesh.vert_hide[v]=false;
   if select{mesh.vert_select[v]=true;}}}}
/// Connected face islands through shared edges (disjoint-set upstream).
pub fn face_islands(mesh:&Mesh)->Vec<Vec<usize>>{
 let mut seen=vec![false;mesh.faces.len()];let mut islands=Vec::new();
 for f in 0..mesh.faces.len(){
  if seen[f]||mesh.face_hide.get(f).copied().unwrap_or(false){continue;}
  let mut island=Vec::new();let mut q=VecDeque::from([f]);seen[f]=true;
  while let Some(c)=q.pop_front(){island.push(c);
   for n in mesh.face_neighbors(c){
    if !seen[n]&&!mesh.face_hide.get(n).copied().unwrap_or(false){
     seen[n]=true;q.push_back(n);}}}
  islands.push(island);}
 islands}
/// paintface_select_linked: select island(s) touching selected faces,
/// or the island containing `pick` when given.
pub fn paintface_select_linked(mesh:&mut Mesh,pick:Option<usize>,select:bool){
 mesh.ensure();
 for island in face_islands(mesh){
  let hit=match pick{Some(p)=>island.contains(&p),
   None=>island.iter().any(|&f|mesh.face_select[f])};
  if hit{for f in island{mesh.face_select[f]=select;}}}}
pub fn paintvert_select_linked(mesh:&mut Mesh,pick:Option<usize>,select:bool){
 mesh.ensure();
 let seeds:Vec<usize>=match pick{Some(p)=>vec![p],
  None=>(0..mesh.positions.len()).filter(|&v|mesh.vert_select[v]).collect()};
 let mut seen=vec![false;mesh.positions.len()];
 let mut q:VecDeque<usize>=seeds.into_iter().collect();
 for &s in &q{if s<seen.len(){seen[s]=true;}}
 while let Some(v)=q.pop_front(){
  if v<mesh.vert_select.len(){mesh.vert_select[v]=select;}
  for n in mesh.vert_neighbors(v){
   if !seen[n]&&!mesh.vert_hide[n]{seen[n]=true;q.push_back(n);}}}}
/// Opposing edge index in a quad-like face, for loop following.
pub fn get_opposing_edge_index(face_len:usize,edge_pos:usize)->Option<usize>{
 if face_len<4||edge_pos>=face_len{None}
 else{Some((edge_pos+face_len/2)%face_len)}}
/// Follow a face loop: cross opposing edges of quads from a start face.
pub fn follow_face_loop(mesh:&Mesh,start:usize)->Vec<usize>{
 let mut out=vec![start];let mut cur=start;let mut came:Option<usize>=None;
 loop{
  let fe=match mesh.face_edges.get(cur){Some(v)=>v.clone(),None=>break};
  let entry=came.and_then(|e|fe.iter().position(|&x|x==e)).unwrap_or(0);
  let Some(opp)=get_opposing_edge_index(fe.len(),entry)else{break};
  let edge=fe[opp];
  let next=mesh.face_edges.iter().enumerate()
   .find(|(g,ge)|*g!=cur&&ge.contains(&edge)).map(|(g,_)|g);
  match next{Some(n)if !out.contains(&n)=>{out.push(n);came=Some(edge);cur=n;}
   _=>break}}
 out}
pub fn paintface_select_loop(mesh:&mut Mesh,start:usize,select:bool){
 mesh.ensure();
 for f in follow_face_loop(mesh,start){mesh.face_select[f]=select;}}
fn poly_has_neighbor(mesh:&Mesh,f:usize,want_selected:bool)->bool{
 mesh.face_neighbors(f).iter().any(|&n|
  mesh.face_select.get(n).copied().unwrap_or(false)==want_selected
  &&!mesh.face_hide.get(n).copied().unwrap_or(false))}
/// paintface_select_more/less; face_step expands through face adjacency,
/// otherwise through shared vertices.
pub fn paintface_select_more(mesh:&mut Mesh,face_step:bool){
 mesh.ensure();let old=mesh.face_select.clone();
 for f in 0..mesh.faces.len(){
  if old[f]||mesh.face_hide[f]{continue;}
  let hit=if face_step{poly_has_neighbor(mesh,f,true)}
   else{mesh.faces[f].iter().any(|&v|mesh.faces.iter().enumerate()
     .any(|(g,face)|old[g]&&face.contains(&v)))};
  if hit{mesh.face_select[f]=true;}}}
pub fn paintface_select_less(mesh:&mut Mesh,face_step:bool){
 mesh.ensure();let old=mesh.face_select.clone();
 for f in 0..mesh.faces.len(){
  if !old[f]{continue;}
  let boundary=if face_step{poly_has_neighbor(mesh,f,false)}
   else{mesh.faces[f].iter().any(|&v|mesh.faces.iter().enumerate()
     .any(|(g,face)|!old[g]&&face.contains(&v)))};
  if boundary{mesh.face_select[f]=false;}}}
pub fn paintvert_select_more(mesh:&mut Mesh,_face_step:bool){
 mesh.ensure();let old=mesh.vert_select.clone();
 for v in 0..mesh.positions.len(){
  if !old[v]&&mesh.vert_neighbors(v).iter().any(|&n|old[n]){
   mesh.vert_select[v]=true;}}}
pub fn paintvert_select_less(mesh:&mut Mesh,_face_step:bool){
 mesh.ensure();let old=mesh.vert_select.clone();
 for v in 0..mesh.positions.len(){
  if old[v]&&mesh.vert_neighbors(v).iter().any(|&n|!old[n]){
   mesh.vert_select[v]=false;}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DeselectAction{Select,Deselect,Invert}
pub fn paintface_deselect_all_visible(mesh:&mut Mesh,action:DeselectAction)->bool{
 mesh.ensure();let mut changed=false;
 for f in 0..mesh.faces.len(){
  if mesh.face_hide[f]{continue;}
  let new=match action{DeselectAction::Select=>true,
   DeselectAction::Deselect=>false,DeselectAction::Invert=>!mesh.face_select[f]};
  changed|=new!=mesh.face_select[f];mesh.face_select[f]=new;}
 changed}
pub fn paintvert_deselect_all_visible(mesh:&mut Mesh,action:DeselectAction)->bool{
 mesh.ensure();let mut changed=false;
 for v in 0..mesh.positions.len(){
  if mesh.vert_hide[v]{continue;}
  let new=match action{DeselectAction::Select=>true,
   DeselectAction::Deselect=>false,DeselectAction::Invert=>!mesh.vert_select[v]};
  changed|=new!=mesh.vert_select[v];mesh.vert_select[v]=new;}
 changed}
/// paintface_minmax over selected visible faces.
pub fn paintface_minmax(mesh:&Mesh)->Option<([f32;3],[f32;3])>{
 let mut min=[f32::MAX;3];let mut max=[f32::MIN;3];let mut ok=false;
 for (f,face) in mesh.faces.iter().enumerate(){
  if !mesh.face_select.get(f).copied().unwrap_or(false)
   ||mesh.face_hide.get(f).copied().unwrap_or(false){continue;}
  for &v in face{if let Some(p)=mesh.positions.get(v){
   for i in 0..3{min[i]=min[i].min(p[i]);max[i]=max[i].max(p[i]);}ok=true;}}}
 ok.then_some((min,max))}
/// Select verts not in any face group / face-set (ungrouped).
pub fn paintvert_select_ungrouped(mesh:&mut Mesh,extend:bool){
 mesh.ensure();
 if !extend{for v in mesh.vert_select.iter_mut(){*v=false;}}
 let mut grouped=vec![false;mesh.positions.len()];
 for (f,face) in mesh.faces.iter().enumerate(){
  if mesh.face_set.get(f).copied().unwrap_or(0)!=0{
   for &v in face{if v<grouped.len(){grouped[v]=true;}}}}
 for v in 0..mesh.positions.len(){
  if !grouped[v]&&!mesh.vert_hide[v]{mesh.vert_select[v]=true;}}}
#[cfg(test)]
mod tests{use super::*;
 fn grid()->Mesh{ // two quads sharing an edge
  Mesh{positions:vec![[0.,0.,0.],[1.,0.,0.],[2.,0.,0.],
    [0.,1.,0.],[1.,1.,0.],[2.,1.,0.]],
   edges:vec![[0,1],[1,2],[3,4],[4,5],[0,3],[1,4],[2,5]],
   faces:vec![vec![0,1,4,3],vec![1,2,5,4]],
   face_edges:vec![vec![0,5,2,4],vec![1,6,3,5]],
   ..Default::default()}}
 #[test]fn linked_more_minmax(){let mut m=grid();m.ensure();
  m.face_select[0]=true;paintface_select_linked(&mut m,None,true);
  assert!(m.face_select[1]);
  let (min,max)=paintface_minmax(&m).unwrap();
  assert_eq!((min[0],max[0]),(0.0,2.0));
  paintface_hide(&mut m,false);assert!(m.face_hide[0]);
  paintface_reveal(&mut m,false);assert!(!m.face_hide[0]);}
 #[test]fn vert_more_less(){let mut m=grid();m.ensure();
  m.vert_select[0]=true;paintvert_select_more(&mut m,false);
  assert!(m.vert_select[1]&&m.vert_select[3]&&!m.vert_select[2]);}
}
