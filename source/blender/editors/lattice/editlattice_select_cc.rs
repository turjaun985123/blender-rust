// Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/lattice/editlattice_select.cc";
pub const ORIGINAL_LINES: u32 = 688;
pub const STATUS: &str = "written-partial: view3d projection/pick plumbing, multi-object context iteration and depsgraph tagging";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct BPoint{pub co:[f32;3],pub selected:bool,pub weight:f32}
#[derive(Clone,Debug)]
pub struct Lattice{pub pntsu:usize,pub pntsv:usize,pub pntsw:usize,pub points:Vec<BPoint>}
impl Lattice{
 pub fn new(u:usize,v:usize,w:usize)->Self{let n=u*v*w;
  Self{pntsu:u,pntsv:v,pntsw:w,points:vec![BPoint::default();n]}}
 pub fn index(&self,u:usize,v:usize,w:usize)->usize{(w*self.pntsv+v)*self.pntsu+u}
 pub fn dims(&self)->[usize;3]{[self.pntsu,self.pntsv,self.pntsw]}
 pub fn selected_count(&self)->usize{self.points.iter().filter(|p|p.selected).count()}
}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,pub flags:&'static str,
 pub poll:&'static str,pub exec:&'static str,pub props:&'static [&'static str]}

pub const OPERATORS:&[OperatorDef]=&[
 OperatorDef{idname:"LATTICE_OT_select_random",name:"Select Random",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_operator_editlattice",
  exec:"lattice_select_random_exec",props:&["action","ratio","seed"]},
 OperatorDef{idname:"LATTICE_OT_select_mirror",name:"Select Mirror",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_operator_editlattice",
  exec:"lattice_select_mirror_exec",props:&["extend"]},
 OperatorDef{idname:"LATTICE_OT_select_more",name:"Select More",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_operator_editlattice",
  exec:"lattice_select_more_exec",props:&[]},
 OperatorDef{idname:"LATTICE_OT_select_less",name:"Select Less",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_operator_editlattice",
  exec:"lattice_select_less_exec",props:&[]},
 OperatorDef{idname:"LATTICE_OT_select_all",name:"(De)select All",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_operator_editlattice",
  exec:"lattice_select_all_exec",props:&["action"]},
 OperatorDef{idname:"LATTICE_OT_select_ungrouped",name:"Select Ungrouped",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_operator_editlattice",
  exec:"lattice_select_ungrouped_exec",props:&["extend"]},
];
pub fn ed_lattice_flags_set(lt:&mut Lattice,selected:bool){
 for p in &mut lt.points{p.selected=selected;}}
/// ED_lattice_deselect_all_multi: true if anything was deselected.
pub fn ed_lattice_deselect_all_multi(lattices:&mut [Lattice])->bool{
 let mut changed=false;
 for lt in lattices{if lt.selected_count()>0{changed=true;ed_lattice_flags_set(lt,false);}}
 changed}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SelectAction{Select,Deselect,Toggle,Invert}
/// lattice_select_all_exec incl. toggle resolution against current state.
pub fn select_all(lt:&mut Lattice,action:SelectAction){
 let action=if action==SelectAction::Toggle{
  if lt.selected_count()==lt.points.len()&&!lt.points.is_empty(){
   SelectAction::Deselect}else{SelectAction::Select}}else{action};
 for p in &mut lt.points{match action{
  SelectAction::Select=>{p.selected=true}
  SelectAction::Deselect=>{p.selected=false}
  SelectAction::Invert=>{p.selected=!p.selected}
  SelectAction::Toggle=>unreachable!()}}}}
fn neighbours(lt:&Lattice,i:usize)->Vec<usize>{
 let (u,v,w)=(i%lt.pntsu,(i/lt.pntsu)%lt.pntsv,i/(lt.pntsu*lt.pntsv));
 let mut out=Vec::new();
 for (du,dv,dw) in [(1i32,0,0),(-1,0,0),(0,1,0),(0,-1,0),(0,0,1),(0,0,-1)]{
  let (nu,nv,nw)=(u as i32+du,v as i32+dv,w as i32+dw);
  if nu>=0&&nv>=0&&nw>=0&&(nu as usize)<lt.pntsu&&(nv as usize)<lt.pntsv
   &&(nw as usize)<lt.pntsw{out.push(lt.index(nu as usize,nv as usize,nw as usize));}}
 out}
/// Select More/Less over the UVW grid adjacency.
pub fn select_more_less(lt:&mut Lattice,more:bool)->bool{
 let before:Vec<bool>=lt.points.iter().map(|p|p.selected).collect();
 let mut changed=false;
 for i in 0..lt.points.len(){
  let ns=neighbours(lt,i);
  let new=if more{before[i]||ns.iter().any(|&n|before[n])}
   else{before[i]&&ns.iter().all(|&n|before[n])};
  if new!=before[i]{changed=true;}
  lt.points[i].selected=new;}
 changed}
/// Deterministic xorshift shuffle (seeded, as upstream randomize) + ratio pick.
pub fn select_random(lt:&mut Lattice,select:bool,ratio:f32,seed:u32){
 let n=lt.points.len();if n==0{return;}
 let mut order:Vec<usize>=(0..n).collect();
 let mut state=seed.max(1);
 for i in (1..n).rev(){state^=state<<13;state^=state>>17;state^=state<<5;
  order.swap(i,(state as usize)%(i+1));}
 let count=((ratio.clamp(0.0,1.0)*n as f32).round() as usize).min(n);
 for &i in &order[..count]{lt.points[i].selected=select;}}
/// Mirror selection across one axis (0=U,1=V,2=W); extend keeps old selection.
pub fn select_mirrored(lt:&mut Lattice,axis:usize,extend:bool){
 let before:Vec<bool>=lt.points.iter().map(|p|p.selected).collect();
 if !extend{ed_lattice_flags_set(lt,false);}
 let d=lt.dims();
 for w in 0..lt.pntsw{for v in 0..lt.pntsv{for u in 0..lt.pntsu{
  if before[lt.index(u,v,w)]{
   let (mut mu,mut mv,mut mw)=(u,v,w);
   match axis{0=>mu=d[0]-1-u,1=>mv=d[1]-1-v,_=>mw=d[2]-1-w}
   let i=lt.index(mu,mv,mw);lt.points[i].selected=true;}}}}}
/// Ungrouped = points with no vertex-group weight.
pub fn select_ungrouped(lt:&mut Lattice,extend:bool){
 if !extend{ed_lattice_flags_set(lt,false);}
 for p in &mut lt.points{if p.weight<=0.0{p.selected=true;}}}
/// Pick nearest point in screen space within threshold (ED_lattice_select_pick core).
pub fn select_pick(screen:&[[f32;2]],mouse:[f32;2],threshold_px:f32)->Option<usize>{
 let mut best:Option<(usize,f32)>=None;
 for (i,s) in screen.iter().enumerate(){
  let d=((s[0]-mouse[0]).powi(2)+(s[1]-mouse[1]).powi(2)).sqrt();
  if d<=threshold_px&&best.map_or(true,|(_,bd)|d<bd){best=Some((i,d));}}
 best.map(|(i,_)|i)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn grid_ops(){let mut lt=Lattice::new(3,1,1);
  lt.points[0].selected=true;assert!(select_more_less(&mut lt,true));
  assert_eq!(lt.selected_count(),2);
  select_mirrored(&mut lt,0,false);assert_eq!(lt.selected_count(),2);
  assert!(lt.points[2].selected);
  select_all(&mut lt,SelectAction::Toggle);assert_eq!(lt.selected_count(),3);
  select_all(&mut lt,SelectAction::Toggle);assert_eq!(lt.selected_count(),0);
  select_random(&mut lt,true,1.0,42);assert_eq!(lt.selected_count(),3);}}
