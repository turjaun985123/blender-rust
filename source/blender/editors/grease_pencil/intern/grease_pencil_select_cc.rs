//! Rust conversion of `source/blender/editors/grease_pencil/intern/grease_pencil_select.cc` (upstream commit 7d892b4e).
//! Editor convention: definition tables plus substantive logic over
//! stand-ins; UI/RNA/depsgraph execution is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/grease_pencil/intern/grease_pencil_select.cc";
pub const ORIGINAL_LINES: u32 = 1509;
pub const STATUS: &str = "written-partial: cursor pick raycast, RNA property registration and depsgraph tagging recorded as actions; attribute domains reduced to point/curve selection masks";

#[derive(Clone,Debug,PartialEq)]
pub struct Curve{pub points:usize,pub cyclic:bool,pub layer:usize,pub material:usize,pub radius:f32,pub opacity:f32,pub vertex_color:[f32;4],pub is_fill:bool,pub stroke_type:u8}
#[derive(Clone,Debug,Default)]
pub struct Drawing{pub curves:Vec<Curve>,pub point_sel:Vec<bool>,pub curve_sel:Vec<bool>}
impl Drawing{
 pub fn new(curves:Vec<Curve>)->Self{let n:usize=curves.iter().map(|c|c.points).sum();let m=curves.len();Self{curves,point_sel:vec![false;n],curve_sel:vec![false;m]}}
 pub fn offsets(&self)->Vec<usize>{let mut o=vec![0];for c in &self.curves{o.push(o.last().unwrap()+c.points);}o}
 pub fn sync_curve_from_points(&mut self){let o=self.offsets();for i in 0..self.curves.len(){self.curve_sel[i]=self.point_sel[o[i]..o[i+1]].iter().any(|&s|s);}}
 pub fn sync_points_from_curves(&mut self){let o=self.offsets();for i in 0..self.curves.len(){for j in o[i]..o[i+1]{self.point_sel[j]=self.curve_sel[i];}}}
 pub fn selected_points(&self)->usize{self.point_sel.iter().filter(|&&s|s).count()}
}
pub fn clamp_range(v:usize,lo:usize,hi:usize)->usize{v.clamp(lo,hi)}
/// Visit each segment (curve, local index, global a, global b); cyclic wraps.
pub fn foreach_curve_segment<F:FnMut(usize,usize,usize,usize)>(d:&Drawing,mut f:F){
 let o=d.offsets();for (ci,c) in d.curves.iter().enumerate(){if c.points<2{continue;}
  let segs=if c.cyclic{c.points}else{c.points-1};
  for s in 0..segs{f(ci,s,o[ci]+s,o[ci]+(s+1)%c.points);}}}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum SelectAction{Select,Deselect,Invert}
pub fn apply_mask_as_selection(sel:&mut[bool],mask:&[bool],action:SelectAction){
 for (s,&m) in sel.iter_mut().zip(mask){if m{*s=match action{SelectAction::Select=>true,SelectAction::Deselect=>false,SelectAction::Invert=>!*s};}}}
pub fn apply_mask_as_segment_selection(d:&mut Drawing,mask:&[bool],action:SelectAction){
 let mut seg=Vec::new();foreach_curve_segment(d,|_,_,a,b|seg.push((a,b)));
 for ((a,b),&m) in seg.iter().zip(mask){if m{for &i in &[*a,*b]{d.point_sel[i]=match action{SelectAction::Select=>true,SelectAction::Deselect=>false,SelectAction::Invert=>!d.point_sel[i]};}}}
 d.sync_curve_from_points();}
#[derive(Clone,Debug,PartialEq)]pub enum Action{TagDrawing,TagSelection,Notifier(&'static str)}
pub fn selection_update(d:&mut Drawing)->Vec<Action>{d.sync_curve_from_points();vec![Action::TagSelection,Action::TagDrawing]}
pub fn select_all_exec(d:&mut Drawing,action:SelectAction)->Vec<Action>{
 let all=vec![true;d.point_sel.len()];apply_mask_as_selection(&mut d.point_sel,&all,action);selection_update(d)}
pub fn select_more_exec(d:&mut Drawing)->Vec<Action>{
 let old=d.point_sel.clone();let o=d.offsets();
 for (ci,c) in d.curves.iter().enumerate(){for j in 0..c.points{if old[o[ci]+j]{
   if j>0{d.point_sel[o[ci]+j-1]=true;} if j+1<c.points{d.point_sel[o[ci]+j+1]=true;}
   if c.cyclic{d.point_sel[o[ci]+(j+1)%c.points]=true;d.point_sel[o[ci]+(j+c.points-1)%c.points]=true;}}}}
 selection_update(d)}
pub fn select_less_exec(d:&mut Drawing)->Vec<Action>{
 let old=d.point_sel.clone();let o=d.offsets();
 for (ci,c) in d.curves.iter().enumerate(){for j in 0..c.points{
   let prev=if j>0{old[o[ci]+j-1]}else{c.cyclic&&old[o[ci]+c.points-1]};
   let next=if j+1<c.points{old[o[ci]+j+1]}else{c.cyclic&&old[o[ci]]};
   if !(prev&&next){d.point_sel[o[ci]+j]=false;}}}
 selection_update(d)}
pub fn select_linked_exec(d:&mut Drawing)->Vec<Action>{d.sync_curve_from_points();d.sync_points_from_curves();selection_update(d)}
pub fn select_linked_pick(d:&mut Drawing,curve:Option<usize>,extend:bool)->Vec<Action>{
 if let Some(ci)=curve.filter(|&i|i<d.curves.len()){
  if !extend{for s in &mut d.point_sel{*s=false;}}
  let o=d.offsets();for j in o[ci]..o[ci+1]{d.point_sel[j]=true;}}
 selection_update(d)}
/// Deterministic xorshift RNG stand-in for BLI random.
pub struct Rng(pub u64);
impl Rng{pub fn next_f32(&mut self)->f32{let mut x=self.0.max(1);x^=x<<13;x^=x>>7;x^=x<<17;self.0=x;((x>>40)as f32)/(1u64<<24)as f32}}
pub fn select_random_exec(d:&mut Drawing,seed:u64,ratio:f32,action:SelectAction)->Vec<Action>{
 let mut rng=Rng(seed);let mask:Vec<bool>=(0..d.point_sel.len()).map(|_|rng.next_f32()<ratio.clamp(0.0,1.0)).collect();
 apply_mask_as_selection(&mut d.point_sel,&mask,action);selection_update(d)}
pub fn select_alternate_exec(d:&mut Drawing,skip:usize,offset:usize)->Vec<Action>{
 let step=skip.max(1)+1;let o=d.offsets();let old=d.point_sel.clone();
 for (ci,c) in d.curves.iter().enumerate(){if !(0..c.points).any(|j|old[o[ci]+j]){continue;}
  for j in 0..c.points{d.point_sel[o[ci]+j]=(j+offset)%step==0;}}
 selection_update(d)}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum SelectSimilarMode{Layer,Material,VertexColor,Radius,Opacity}
pub const SELECT_SIMILAR_ITEMS:&[(i32,&str,&str)]=&[(0,"LAYER","Layer"),(1,"MATERIAL","Material"),(2,"VERTEX_COLOR","Vertex Color"),(3,"RADIUS","Radius"),(4,"OPACITY","Opacity")];
pub fn select_similar_by_value<T:PartialEq+Clone>(values:&[T],seed:&[bool])->Vec<bool>{
 let chosen:Vec<&T>=values.iter().zip(seed).filter(|(_,s)|**s).map(|(v,_)|v).collect();
 values.iter().map(|v|chosen.iter().any(|c|*c==v)).collect()}
pub fn select_similar_exec(d:&mut Drawing,mode:SelectSimilarMode,threshold:f32)->Vec<Action>{
 d.sync_curve_from_points();let seed=d.curve_sel.clone();
 let mask:Vec<bool>=match mode{
  SelectSimilarMode::Layer=>select_similar_by_value(&d.curves.iter().map(|c|c.layer).collect::<Vec<_>>(),&seed),
  SelectSimilarMode::Material=>select_similar_by_value(&d.curves.iter().map(|c|c.material).collect::<Vec<_>>(),&seed),
  SelectSimilarMode::Radius=>{let s:Vec<f32>=d.curves.iter().zip(&seed).filter(|(_,x)|**x).map(|(c,_)|c.radius).collect();d.curves.iter().map(|c|s.iter().any(|v|(v-c.radius).abs()<=threshold)).collect()}
  SelectSimilarMode::Opacity=>{let s:Vec<f32>=d.curves.iter().zip(&seed).filter(|(_,x)|**x).map(|(c,_)|c.opacity).collect();d.curves.iter().map(|c|s.iter().any(|v|(v-c.opacity).abs()<=threshold)).collect()}
  SelectSimilarMode::VertexColor=>{let s:Vec<[f32;4]>=d.curves.iter().zip(&seed).filter(|(_,x)|**x).map(|(c,_)|c.vertex_color).collect();d.curves.iter().map(|c|s.iter().any(|v|v.iter().zip(c.vertex_color).all(|(a,b)|(a-b).abs()<=threshold))).collect()}};
 d.curve_sel=mask;d.sync_points_from_curves();selection_update(d)}
pub fn select_ends_exec(d:&mut Drawing,action:SelectAction)->Vec<Action>{
 let o=d.offsets();let mut mask=vec![false;d.point_sel.len()];
 for (ci,c) in d.curves.iter().enumerate(){if c.points>0&&!c.cyclic{mask[o[ci]]=true;mask[o[ci]+c.points-1]=true;}}
 apply_mask_as_selection(&mut d.point_sel,&mask,action);selection_update(d)}
pub fn select_fill_exec(d:&mut Drawing)->Vec<Action>{
 for (i,c) in d.curves.iter().enumerate(){if c.is_fill{d.curve_sel[i]=true;}}
 d.sync_points_from_curves();selection_update(d)}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum SelectionDomain{Point,Curve}
pub fn ensure_selection_domain(d:&mut Drawing,domain:SelectionDomain){
 match domain{SelectionDomain::Point=>d.sync_curve_from_points(),SelectionDomain::Curve=>{d.sync_curve_from_points();d.sync_points_from_curves();}}}
pub fn select_set_mode_exec(current:&mut SelectionDomain,mode:SelectionDomain,d:&mut Drawing)->Vec<Action>{*current=mode;ensure_selection_domain(d,mode);selection_update(d)}
pub fn grease_pencil_material_select_exec(d:&mut Drawing,material:usize,action:SelectAction)->Vec<Action>{
 let mask:Vec<bool>=d.curves.iter().map(|c|c.material==material).collect();
 let mut cs=d.curve_sel.clone();apply_mask_as_selection(&mut cs,&mask,action);d.curve_sel=cs;d.sync_points_from_curves();selection_update(d)}
pub fn grease_pencil_select_by_stroke_type_exec(d:&mut Drawing,stroke_type:u8)->Vec<Action>{
 for (i,c) in d.curves.iter().enumerate(){d.curve_sel[i]=c.stroke_type==stroke_type;}
 d.sync_points_from_curves();selection_update(d)}
pub fn ed_grease_pencil_edit_selection_domain_get()->SelectionDomain{SelectionDomain::Point}
pub fn ed_grease_pencil_sculpt_selection_domain_get()->SelectionDomain{SelectionDomain::Point}
pub fn ed_grease_pencil_vertex_selection_domain_get()->SelectionDomain{SelectionDomain::Point}
pub fn ed_grease_pencil_selection_domain_get(mode:&str)->SelectionDomain{match mode{"EDIT"|"SCULPT"|"VERTEX_PAINT"=>SelectionDomain::Point,_=>SelectionDomain::Curve}}
#[derive(Clone,Debug,PartialEq)]pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub description:&'static str,pub flag:&'static str,pub poll:&'static str,pub properties:&'static[&'static str]}
pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"GREASE_PENCIL_OT_select_all",name:"(De)select All Strokes",description:"(De)select all visible strokes",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable_grease_pencil",properties:&["action"]},
 OperatorDef{idname:"GREASE_PENCIL_OT_select_more",name:"Select More",description:"Grow the selection by one point",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&[]},
 OperatorDef{idname:"GREASE_PENCIL_OT_select_less",name:"Select Less",description:"Shrink the selection by one point",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&[]},
 OperatorDef{idname:"GREASE_PENCIL_OT_select_linked",name:"Select Linked",description:"Select all points in curves with any point selection",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&[]},
 OperatorDef{idname:"GREASE_PENCIL_OT_select_linked_pick",name:"Select Linked Pick",description:"Select all points in the stroke under the cursor",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&["deselect","location"]},
 OperatorDef{idname:"GREASE_PENCIL_OT_select_random",name:"Select Random",description:"Selects random points from the current strokes selection",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&["seed","ratio","action"]},
 OperatorDef{idname:"GREASE_PENCIL_OT_select_alternate",name:"Select Alternate",description:"Select alternated points in strokes with already selected points",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&["skip","offset"]},
 OperatorDef{idname:"GREASE_PENCIL_OT_select_similar",name:"Select Similar",description:"Select all strokes with similar characteristics",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&["mode","threshold"]},
 OperatorDef{idname:"GREASE_PENCIL_OT_select_ends",name:"Select Ends",description:"Select end points of strokes",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&["action"]},
 OperatorDef{idname:"GREASE_PENCIL_OT_select_fill",name:"Select Fill",description:"Select all curves in a fill",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&[]},
 OperatorDef{idname:"GREASE_PENCIL_OT_set_selection_mode",name:"Set Selection Mode",description:"Set selection mode",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&["mode"]},
 OperatorDef{idname:"GREASE_PENCIL_OT_material_select",name:"Select by Material",description:"Select strokes by material",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&["material","action"]},
 OperatorDef{idname:"GREASE_PENCIL_OT_select_by_stroke_type",name:"Select by Stroke Type",description:"Select strokes by type",flag:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"editable",properties:&["type"]},
];
pub fn operatortypes_grease_pencil_select()->&'static[OperatorDef]{OPERATORS}
#[cfg(test)]mod tests{use super::*;
 fn curve(points:usize)->Curve{Curve{points,cyclic:false,layer:0,material:0,radius:1.0,opacity:1.0,vertex_color:[0.0;4],is_fill:false,stroke_type:0}}
 #[test]fn more_less(){let mut d=Drawing::new(vec![curve(5)]);d.point_sel[2]=true;select_more_exec(&mut d);assert_eq!(d.selected_points(),3);select_less_exec(&mut d);assert_eq!(d.selected_points(),1);}
 #[test]fn similar_material(){let mut a=curve(2);a.material=1;let mut d=Drawing::new(vec![a.clone(),curve(2),a]);d.point_sel[0]=true;select_similar_exec(&mut d,SelectSimilarMode::Material,0.0);assert_eq!(d.curve_sel,vec![true,false,true]);}
 #[test]fn alternate_and_ends(){let mut d=Drawing::new(vec![curve(6)]);select_all_exec(&mut d,SelectAction::Select);select_alternate_exec(&mut d,1,0);assert_eq!(d.selected_points(),3);}}
