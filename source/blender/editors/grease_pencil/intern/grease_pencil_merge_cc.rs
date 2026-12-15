// Grease Pencil editor logic converted from `source/blender/editors/grease_pencil/intern/grease_pencil_merge.cc` (upstream 7d892b4e).
// Self-contained stand-ins; UI/RNA/depsgraph execution recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_merge.cc";
pub const ORIGINAL_LINES: u32 = 366;
pub const STATUS: &str = "written-partial: depsgraph/undo and full attribute joining recorded/reduced to point-material stand-ins; layer-group/frame merge logic implemented";

#[derive(Clone,Debug,PartialEq)] pub struct Curve{pub points:Vec<[f32;3]>,pub material:i32,pub cyclic:bool}
#[derive(Clone,Debug,PartialEq)] pub struct Drawing{pub curves:Vec<Curve>}
#[derive(Clone,Debug,PartialEq)] pub struct Frame{pub number:i32,pub drawing:Drawing}
#[derive(Clone,Debug,PartialEq)] pub struct Layer{pub name:String,pub group:Option<usize>,
  pub frames:Vec<Frame>,pub hidden:bool,pub locked:bool,pub opacity:f32}
#[derive(Clone,Debug,PartialEq)] pub struct LayerGroup{pub name:String,pub parent:Option<usize>}
#[derive(Clone,Debug,Default)] pub struct GreasePencil{pub layers:Vec<Layer>,pub groups:Vec<LayerGroup>,
  pub materials:Vec<String>}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum InsertKeyframe{KeepExisting,Replace,Skip}
/// Copy group hierarchy (without layers); returns old->new group index map.
pub fn copy_layer_groups_without_layers(src:&GreasePencil,dst:&mut GreasePencil)->Vec<Option<usize>>{
  let mut map=vec![None;src.groups.len()];
  // Parents first: repeatedly copy groups whose parent is resolved.
  let mut remaining:Vec<usize>=(0..src.groups.len()).collect();
  while !remaining.is_empty(){let mut progressed=false;
    remaining.retain(|&i|{let parent=src.groups[i].parent;
      if parent.is_none()||map[parent.unwrap()].is_some(){
        let new_parent=parent.and_then(|p|map[p]);
        // Reuse an existing group with same name+parent.
        let existing=dst.groups.iter().position(|g|g.name==src.groups[i].name&&g.parent==new_parent);
        map[i]=Some(existing.unwrap_or_else(||{dst.groups.push(LayerGroup{
          name:src.groups[i].name.clone(),parent:new_parent});dst.groups.len()-1}));
        progressed=true;false}else{true}});
    if !progressed{break;}} // cyclic parents: leave unmapped
  map}
/// Layer indices ordered so parents/groups precede children, stable otherwise.
pub fn get_sorted_layer_parents(gp:&GreasePencil)->Vec<usize>{
  let mut idx:Vec<usize>=(0..gp.layers.len()).collect();
  idx.sort_by_key(|&i|(gp.layers[i].group.map_or(0,|g|group_depth(gp,g)+1),i));idx}
fn group_depth(gp:&GreasePencil,mut g:usize)->usize{let mut d=0;
  while let Some(p)=gp.groups.get(g).and_then(|gr|gr.parent){d+=1;g=p;if d>64{break;}}d}
pub fn join_curves(dst:&mut Drawing,src:&Drawing,material_offset:i32)->usize{
  let mut c=0;for curve in &src.curves{let mut nc=curve.clone();
    if nc.material>=0{nc.material+=material_offset;}dst.curves.push(nc);c+=1;}c}
fn material_offset(src:&GreasePencil,dst:&mut GreasePencil)->i32{
  let offset=dst.materials.len() as i32;
  for m in &src.materials{if !dst.materials.contains(m){dst.materials.push(m.clone());}}
  // Offset is only exact when all appended; name lookup below fixes indices.
  let _=offset;0}
fn remap_materials(src:&GreasePencil,dst_materials:&[String],drawing:&mut Drawing){
  for c in &mut drawing.curves{if c.material>=0{
    if let Some(name)=src.materials.get(c.material as usize){
      c.material=dst_materials.iter().position(|m|m==name).map_or(-1,|i|i as i32);}}}}
/// Merge src layers into dst: same-name layers merge frames, others are copied.
pub fn merge_layers(src:&GreasePencil,dst:&mut GreasePencil,conflict:InsertKeyframe)->Vec<String>{
  let group_map=copy_layer_groups_without_layers(src,dst);
  material_offset(src,dst);let dst_materials=dst.materials.clone();let mut actions=Vec::new();
  for &li in &get_sorted_layer_parents(src){let layer=&src.layers[li];
    let group=layer.group.and_then(|g|group_map.get(g).copied().flatten());
    if let Some(existing)=dst.layers.iter_mut().find(|l|l.name==layer.name){
      for frame in &layer.frames{
        if let Some(ef)=existing.frames.iter_mut().find(|f|f.number==frame.number){
          match conflict{
            InsertKeyframe::KeepExisting|InsertKeyframe::Skip=>{},
            InsertKeyframe::Replace=>{let mut d=frame.drawing.clone();
              remap_materials(src,&dst_materials,&mut d);ef.drawing=d;}}
        }else{let mut d=frame.drawing.clone();remap_materials(src,&dst_materials,&mut d);
          existing.frames.push(Frame{number:frame.number,drawing:d});}}
      existing.frames.sort_by_key(|f|f.number);
      actions.push(format!("merge:{}",layer.name));
    }else{let mut copy=layer.clone();copy.group=group;
      for f in &mut copy.frames{remap_materials(src,&dst_materials,&mut f.drawing);}
      dst.layers.push(copy);actions.push(format!("copy:{}",layer.name));}}
  actions.push("tag:depsgraph".into());actions}
#[cfg(test)] mod tests{use super::*;
 fn gp()->GreasePencil{GreasePencil{materials:vec!["Ink".into()],
   groups:vec![LayerGroup{name:"G".into(),parent:None}],
   layers:vec![Layer{name:"A".into(),group:Some(0),hidden:false,locked:false,opacity:1.,
     frames:vec![Frame{number:1,drawing:Drawing{curves:vec![Curve{points:vec![[0.,0.,0.]],material:0,cyclic:false}]}}]}]}}
 #[test]fn merge_copies_group_and_layer(){let src=gp();let mut dst=GreasePencil::default();
   merge_layers(&src,&mut dst,InsertKeyframe::Replace);
   assert_eq!(dst.groups.len(),1);assert_eq!(dst.layers[0].group,Some(0));
   assert_eq!(dst.materials,vec!["Ink".to_string()]);}
 #[test]fn merge_same_name_frames(){let src=gp();let mut dst=gp();dst.layers[0].frames[0].number=5;
   merge_layers(&src,&mut dst,InsertKeyframe::Replace);
   assert_eq!(dst.layers.len(),1);assert_eq!(dst.layers[0].frames.len(),2);}
 #[test]fn conflict_keep(){let src=gp();let mut dst=gp();
   dst.layers[0].frames[0].drawing.curves.clear();
   merge_layers(&src,&mut dst,InsertKeyframe::KeepExisting);
   assert!(dst.layers[0].frames[0].drawing.curves.is_empty());}
 #[test]fn join_curves_offset(){let mut d=Drawing{curves:vec![]};
   let s=Drawing{curves:vec![Curve{points:vec![],material:1,cyclic:false}]};
   join_curves(&mut d,&s,2);assert_eq!(d.curves[0].material,3);}}
