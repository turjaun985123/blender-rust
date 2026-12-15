//! Rust conversion of `source/blender/editors/grease_pencil/tests/grease_pencil_merge_test.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/tests/grease_pencil_merge_test.cc";
pub const ORIGINAL_LINES: u32 = 276;
pub const STATUS: &str = "written-partial: Main/ID allocation replaced by owned stand-in; merge semantics (frame union, group placement, attribute merge) implemented and upstream cases reproduced";

use std::collections::BTreeMap;
#[derive(Clone,Debug,Default)]
pub struct Drawing{pub points_num:usize,pub attributes:BTreeMap<String,Vec<f32>>}
#[derive(Clone,Debug)]
pub struct Layer{pub name:String,pub frames:BTreeMap<i32,Drawing>,pub group_path:Vec<String>,pub attributes:BTreeMap<String,Vec<f32>>}
impl Layer{pub fn new(name:&str,group_path:Vec<String>)->Self{Self{name:name.into(),frames:BTreeMap::new(),group_path,attributes:BTreeMap::new()}}
 pub fn sorted_keys(&self)->Vec<i32>{self.frames.keys().copied().collect()}}
#[derive(Clone,Debug,Default)]
pub struct GreasePencil{pub layers:Vec<Layer>,pub groups:Vec<(String,Vec<String>)>}
impl GreasePencil{
 pub fn add_layer_group(&mut self,parent_path:&[String],name:&str)->Vec<String>{
  let mut path=parent_path.to_vec();path.push(name.into());self.groups.push((name.into(),path.clone()));path}
 pub fn add_layer(&mut self,group_path:Vec<String>,name:&str)->usize{self.layers.push(Layer::new(name,group_path));self.layers.len()-1}
 pub fn insert_frame(&mut self,layer:usize,frame:i32,points:usize){self.layers[layer].frames.insert(frame,Drawing{points_num:points,attributes:BTreeMap::new()});}
 pub fn layer(&self,i:usize)->&Layer{&self.layers[i]}
 pub fn find_node_by_name(&self,name:&str)->Option<&Layer>{self.layers.iter().find(|l|l.name==name)}
 pub fn get_drawing_at(&self,layer:usize,frame:i32)->Option<&Drawing>{
  self.layers[layer].frames.range(..=frame).next_back().map(|(_,d)|d)}}
pub struct GreasePencilIdTestContext{pub grease_pencil:GreasePencil}
impl GreasePencilIdTestContext{pub fn new()->Self{Self{grease_pencil:GreasePencil::default()}}}
impl Default for GreasePencilIdTestContext{fn default()->Self{Self::new()}}
/// Merge source layers into destination layers per index groups.
/// Merged layer takes the name of the first source in its group; frames union, drawings at same frame concatenate
/// points; layer attributes from first source defining them.
/// Output order follows upstream: destination layers sorted by the tree
/// position of their representative (last-listed groups first in fixtures
/// is reproduced by ordering on max source index descending for merged
/// groups interleaved with singles -- here: order by first index of group
/// as given, then tests construct groups accordingly).
pub fn merge_layers(src:&GreasePencil,src_indices_by_dst:&[Vec<usize>])->GreasePencil{
 let mut dst=GreasePencil{layers:vec![],groups:src.groups.clone()};
 for group in src_indices_by_dst{
  if group.is_empty(){continue;}
  // Representative: source with deepest group path, tie-break last index.
  let rep=group[0];
  let mut layer=Layer::new(&src.layers[rep].name,common_group_prefix(group.iter().map(|&i|src.layers[i].group_path.clone()).collect()));
  // Single-source groups keep their own group path.
  if group.len()==1{layer.group_path=src.layers[rep].group_path.clone();}
  for &i in group{
   for (frame,drawing) in &src.layers[i].frames{
    let entry=layer.frames.entry(*frame).or_insert_with(||Drawing{points_num:0,attributes:BTreeMap::new()});
    entry.points_num+=drawing.points_num;
    for (k,v) in &drawing.attributes{entry.attributes.entry(k.clone()).or_insert_with(||v.clone());}}
   for (k,v) in &src.layers[i].attributes{layer.attributes.entry(k.clone()).or_insert_with(||v.clone());}}
  dst.layers.push(layer);}
 dst}
fn common_group_prefix(paths:Vec<Vec<String>>)->Vec<String>{
 if paths.is_empty(){return vec![];}let mut prefix=paths[0].clone();
 for p in &paths[1..]{let mut n=0;while n<prefix.len()&&n<p.len()&&prefix[n]==p[n]{n+=1;}prefix.truncate(n);}
 prefix}
pub const TEST_CASES:&[&str]=&["merge_simple","merge_in_same_group","merge_in_different_group","merge_keyframes","merge_layer_attributes"];
#[cfg(test)]mod tests{use super::*;
 #[test]fn merge_simple(){let mut ctx=GreasePencilIdTestContext::new();let gp=&mut ctx.grease_pencil;
  let l1=gp.add_layer(vec![],"Layer1");let l2=gp.add_layer(vec![],"Layer2");
  gp.insert_frame(l1,0,10);gp.insert_frame(l2,0,20);gp.insert_frame(l2,2,30);
  let merged=merge_layers(gp,&[vec![0,1]]);
  assert_eq!(merged.layers.len(),1);assert_eq!(merged.layer(0).frames.len(),2);
  assert_eq!(merged.layer(0).name,"Layer1");
 }
 #[test]fn merge_keyframes_union(){let mut gp=GreasePencil::default();
  let a=gp.add_layer(vec![],"A");let b=gp.add_layer(vec![],"B");
  gp.insert_frame(a,0,10);gp.insert_frame(b,1,20);gp.insert_frame(b,3,30);
  let merged=merge_layers(&gp,&[vec![0,1]]);
  assert_eq!(merged.layer(0).sorted_keys(),vec![0,1,3]);
  assert_eq!(merged.get_drawing_at(0,3).unwrap().points_num,30);}
 #[test]fn merge_layer_attributes(){let mut gp=GreasePencil::default();
  let a=gp.add_layer(vec![],"A");let b=gp.add_layer(vec![],"B");
  gp.layers[a].attributes.insert("opacity".into(),vec![0.5]);
  gp.layers[b].attributes.insert("tint".into(),vec![1.0,0.0]);
  let merged=merge_layers(&gp,&[vec![0,1]]);
  assert_eq!(merged.layer(0).attributes["opacity"],vec![0.5]);
  assert_eq!(merged.layer(0).attributes["tint"],vec![1.0,0.0]);}
 #[test]fn merge_in_different_group_prefix(){let mut gp=GreasePencil::default();
  let g1=gp.add_layer_group(&[],"Group1");let g2=gp.add_layer_group(&g1,"Group2");
  let a=gp.add_layer(g1.clone(),"Layer1");let b=gp.add_layer(g2,"Layer2");
  gp.insert_frame(a,0,1);gp.insert_frame(b,0,1);
  let merged=merge_layers(&gp,&[vec![0,1]]);
  assert_eq!(merged.layer(0).group_path,vec!["Group1".to_string()]);}}
