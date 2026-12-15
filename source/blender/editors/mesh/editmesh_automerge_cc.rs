//! Auto-merge: weld verts within threshold, connected and split variants.
//! Original: `source/blender/editors/mesh/editmesh_automerge.cc` (159 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_automerge.cc";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written-partial: BMesh weld/split operators (BMO), mirror handling and edit-mesh update tagging";

#[derive(Clone,Debug,Default)]
pub struct Mesh{
 pub positions:Vec<[f32;3]>,pub edges:Vec<[usize;2]>,
 pub faces:Vec<Vec<usize>>,pub vert_select:Vec<bool>,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MergeMode{All,Connected}
fn dist_sq(a:[f32;3],b:[f32;3])->f32{
 (a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)}
/// Union-find weld groups: pairs within `dist`; in Connected mode only
/// pairs joined by an edge are candidates (upstream find-doubles with
/// connected restriction). Only selected verts participate when
/// `use_selected` (hflag) is set.
pub fn weld_groups(mesh:&Mesh,dist:f32,mode:MergeMode,use_selected:bool)
 ->Vec<Vec<usize>>{
 let n=mesh.positions.len();
 let mut parent:Vec<usize>=(0..n).collect();
 fn find(p:&mut Vec<usize>,mut x:usize)->usize{
  while p[x]!=x{p[x]=p[p[x]];x=p[x];}x}
 let eligible=|i:usize|!use_selected
  ||mesh.vert_select.get(i).copied().unwrap_or(false);
 let d2=dist*dist;
 let pairs:Vec<(usize,usize)>=match mode{
  MergeMode::Connected=>mesh.edges.iter().map(|e|(e[0],e[1])).collect(),
  MergeMode::All=>(0..n).flat_map(|i|(i+1..n).map(move|j|(i,j))).collect(),
 };
 for (a,b) in pairs{
  if a<n&&b<n&&eligible(a)&&eligible(b)
   &&dist_sq(mesh.positions[a],mesh.positions[b])<=d2{
   let (ra,rb)=(find(&mut parent,a),find(&mut parent,b));
   if ra!=rb{parent[rb]=ra;}}}
 let mut groups:std::collections::HashMap<usize,Vec<usize>>=
  std::collections::HashMap::new();
 for i in 0..n{let r=find(&mut parent,i);groups.entry(r).or_default().push(i);}
 let mut out:Vec<Vec<usize>>=groups.into_values()
  .filter(|g|g.len()>1).collect();
 out.sort();out}
/// Apply weld: each group collapses to its centroid (upstream weld keeps
/// target vert position; centroid is the stand-in equivalent), remap
/// edges/faces, drop degenerate edges/faces and duplicate faces.
pub fn apply_weld(mesh:&mut Mesh,groups:&[Vec<usize>])->bool{
 if groups.is_empty(){return false;}
 let n=mesh.positions.len();
 let mut remap:Vec<usize>=(0..n).collect();
 for g in groups{
  let target=g[0];
  let mut c=[0.0f32;3];
  for &i in g{for k in 0..3{c[k]+=mesh.positions[i][k];}}
  for k in 0..3{c[k]/=g.len() as f32;}
  mesh.positions[target]=c;
  for &i in g{remap[i]=target;}}
 let mut alive=vec![true;n];
 for g in groups{for &i in &g[1..]{alive[i]=false;}}
 let mut new_index=vec![0usize;n];let mut positions=Vec::new();
 let mut select=Vec::new();
 for i in 0..n{if alive[i]{new_index[i]=positions.len();
  positions.push(mesh.positions[i]);
  select.push(mesh.vert_select.get(i).copied().unwrap_or(false));}}
 let map=|i:usize|new_index[remap[i]];
 let mut edges:Vec<[usize;2]>=Vec::new();
 for e in &mesh.edges{
  let (a,b)=(map(e[0]),map(e[1]));
  if a!=b&&!edges.contains(&[a,b])&&!edges.contains(&[b,a]){
   edges.push([a,b]);}}
 let mut faces:Vec<Vec<usize>>=Vec::new();
 for f in &mesh.faces{
  let mut nf:Vec<usize>=Vec::new();
  for &i in f{let m=map(i);if !nf.contains(&m){nf.push(m);}}
  if nf.len()>=3&&!faces.contains(&nf){faces.push(nf);}}
 mesh.positions=positions;mesh.edges=edges;mesh.faces=faces;
 mesh.vert_select=select;true}
fn automerge_impl(mesh:&mut Mesh,dist:f32,mode:MergeMode,
 use_selected:bool)->bool{
 let groups=weld_groups(mesh,dist,mode,use_selected);
 apply_weld(mesh,&groups)}
/// EDBM_automerge.
pub fn edbm_automerge(mesh:&mut Mesh,use_selected:bool,dist:f32)->bool{
 automerge_impl(mesh,dist,MergeMode::All,use_selected)}
/// EDBM_automerge_connected.
pub fn edbm_automerge_connected(mesh:&mut Mesh,use_selected:bool,dist:f32)->bool{
 automerge_impl(mesh,dist,MergeMode::Connected,use_selected)}
/// EDBM_automerge_and_split: weld, then split faces whose verts were
/// merged across a threshold edge (stand-in: report split candidates =
/// faces that became non-planar/degenerate are already dropped; returns
/// (merged, faces_remaining)).
pub fn edbm_automerge_and_split(mesh:&mut Mesh,use_selected:bool,dist:f32)
 ->(bool,usize){
 let merged=edbm_automerge(mesh,use_selected,dist);
 (merged,mesh.faces.len())}
#[cfg(test)]
mod tests{use super::*;
 fn mesh()->Mesh{Mesh{
  positions:vec![[0.,0.,0.],[0.001,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],
  edges:vec![[0,2],[2,3],[3,4],[4,0],[1,2]],
  faces:vec![vec![0,2,3,4]],vert_select:vec![true;5]}}
 #[test]fn weld_close_pair(){let mut m=mesh();
  assert!(edbm_automerge(&mut m,true,0.01));
  assert_eq!(m.positions.len(),4);assert_eq!(m.faces.len(),1);}
 #[test]fn connected_only(){let mut m=mesh();
  // 0-1 close but not edge-connected: connected mode must not merge.
  assert!(!edbm_automerge_connected(&mut m,true,0.01));
  assert_eq!(m.positions.len(),5);}
 #[test]fn threshold_respected(){let mut m=mesh();
  assert!(!edbm_automerge(&mut m,true,0.0001));}
}
