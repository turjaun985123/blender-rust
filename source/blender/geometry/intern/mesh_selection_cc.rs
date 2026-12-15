// Selection conversion between mesh domains. Port of upstream logic over
// stand-in spans; IndexMask is represented as sorted `Vec<i32>`.
pub const ORIGINAL_PATH:&str="source/blender/geometry/intern/mesh_selection.cc";
pub const ORIGINAL_LINES:u32=107;
pub const STATUS:&str="written";
fn mask_from_bools(b:&[bool])->Vec<i32>{b.iter().enumerate().filter(|(_,v)|**v).map(|(i,_)|i as i32).collect()}
fn bools_from_mask(mask:&[i32],n:usize)->Vec<bool>{let mut v=vec![false;n];for &i in mask{if i>=0&&(i as usize)<n{v[i as usize]=true;}}v}
/// Vertex selected iff used by a selected edge.
pub fn vert_selection_from_edge(edges:&[[i32;2]],edge_mask:&[i32],verts_num:usize)->Vec<i32>{
 let mut sel=vec![false;verts_num];
 for &e in edge_mask{if let Some(ed)=edges.get(e as usize){for &v in ed{if v>=0&&(v as usize)<verts_num{sel[v as usize]=true;}}}}
 mask_from_bools(&sel)}
/// Corner (mapped) selection from faces: corners of selected faces.
pub fn mapped_corner_selection_from_face(face_offsets:&[i32],face_mask:&[i32])->Vec<i32>{
 let mut out=Vec::new();
 for &f in face_mask{let f=f as usize;if f+1<face_offsets.len(){out.extend(face_offsets[f]..face_offsets[f+1]);}}
 out.sort_unstable();out.dedup();out}
pub fn vert_selection_from_face(face_offsets:&[i32],face_mask:&[i32],corner_verts:&[i32],verts_num:usize)->Vec<i32>{
 let mut sel=vec![false;verts_num];
 for c in mapped_corner_selection_from_face(face_offsets,face_mask){let v=corner_verts[c as usize];if v>=0&&(v as usize)<verts_num{sel[v as usize]=true;}}
 mask_from_bools(&sel)}
pub fn edge_selection_from_face(face_offsets:&[i32],face_mask:&[i32],corner_edges:&[i32],edges_num:usize)->Vec<i32>{
 let mut sel=vec![false;edges_num];
 for c in mapped_corner_selection_from_face(face_offsets,face_mask){let e=corner_edges[c as usize];if e>=0&&(e as usize)<edges_num{sel[e as usize]=true;}}
 mask_from_bools(&sel)}
/// Edge selected iff both endpoints selected.
pub fn edge_selection_from_vert(edges:&[[i32;2]],vert_selection:&[bool])->Vec<i32>{
 mask_from_bools(&edges.iter().map(|e|e.iter().all(|&v|v>=0&&vert_selection.get(v as usize).copied().unwrap_or(false))).collect::<Vec<_>>())}
/// Face selected iff all its corner verts selected (empty faces never).
pub fn face_selection_from_vert(face_offsets:&[i32],corner_verts:&[i32],vert_selection:&[bool])->Vec<i32>{
 let mut out=Vec::new();
 for f in 0..face_offsets.len().saturating_sub(1){let r=face_offsets[f] as usize..face_offsets[f+1] as usize;
  if !r.is_empty()&&r.clone().all(|c|{let v=corner_verts[c];v>=0&&vert_selection.get(v as usize).copied().unwrap_or(false)}){out.push(f as i32);}}
 out}
pub fn face_selection_from_edge(face_offsets:&[i32],corner_edges:&[i32],edge_mask:&[bool])->Vec<i32>{
 let mut out=Vec::new();
 for f in 0..face_offsets.len().saturating_sub(1){let r=face_offsets[f] as usize..face_offsets[f+1] as usize;
  if !r.is_empty()&&r.clone().all(|c|{let e=corner_edges[c];e>=0&&edge_mask.get(e as usize).copied().unwrap_or(false)}){out.push(f as i32);}}
 out}
/// Face from mapped corners: face selected iff every corner is in the set.
pub fn face_selection_from_mapped_corner(face_offsets:&[i32],corner_mask:&[i32])->Vec<i32>{
 let total=*face_offsets.last().unwrap_or(&0) as usize;
 let sel=bools_from_mask(corner_mask,total);
 let mut out=Vec::new();
 for f in 0..face_offsets.len().saturating_sub(1){let mut r=face_offsets[f] as usize..face_offsets[f+1] as usize;
  if !r.is_empty()&&r.all(|c|sel[c]){out.push(f as i32);}}
 out}
#[cfg(test)]mod tests{use super::*;
 #[test]fn conversions(){let edges=[[0,1],[1,2],[2,3]];
  assert_eq!(vert_selection_from_edge(&edges,&[1],4),vec![1,2]);
  assert_eq!(edge_selection_from_vert(&edges,&[true,true,false,false]),vec![0]);
  let off=[0,3];let cv=[0,1,2];let ce=[0,1,2];
  assert_eq!(vert_selection_from_face(&off,&[0],&cv,4),vec![0,1,2]);
  assert_eq!(edge_selection_from_face(&off,&[0],&ce,3),vec![0,1,2]);
  assert_eq!(face_selection_from_vert(&off,&cv,&[true,true,true,false]),vec![0]);
  assert!(face_selection_from_vert(&off,&cv,&[true,true,false,false]).is_empty());
  assert_eq!(face_selection_from_mapped_corner(&off,&[0,1,2]),vec![0]);}}
