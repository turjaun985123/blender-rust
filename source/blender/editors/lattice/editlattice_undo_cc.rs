//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/lattice/editlattice_undo.cc";
pub const ORIGINAL_LINES: u32 = 364;
pub const STATUS: &str = "written-partial: global undo stack integration, ID remapping and edit-mode object validation";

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

#[derive(Clone,Debug)]
pub struct UndoLattice{pub pntsu:usize,pub pntsv:usize,pub pntsw:usize,
 pub points:Vec<BPoint>,pub shapenr:i32,pub object_name:String}
impl UndoLattice{
 pub fn len(&self)->usize{self.pntsu*self.pntsv*self.pntsw}
 pub fn from_editlatt(lt:&Lattice,shapenr:i32,object_name:&str)->Self{
  Self{pntsu:lt.pntsu,pntsv:lt.pntsv,pntsw:lt.pntsw,points:lt.points.clone(),
   shapenr,object_name:object_name.to_string()}}
 /// undolatt_to_editlatt: copy back only when dimensions still match.
 pub fn to_editlatt(&self,lt:&mut Lattice)->bool{
  if lt.pntsu!=self.pntsu||lt.pntsv!=self.pntsv||lt.pntsw!=self.pntsw{return false;}
  lt.points=self.points.clone();true}
}
/// validate_undoLatt: stored count must equal pntsu*pntsv*pntsw.
pub fn validate_undo_latt(ult:&UndoLattice)->bool{ult.points.len()==ult.len()}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum UndoDirection{Undo,Redo}
#[derive(Clone,Debug,Default)]
pub struct UndoStep{pub data:Vec<UndoLattice>}
impl UndoStep{
 /// step_encode: snapshot every edit lattice; empty when not in lattice edit mode.
 pub fn encode(lattices:&[(Lattice,i32,String)])->Self{
  Self{data:lattices.iter().map(|(lt,s,n)|UndoLattice::from_editlatt(lt,*s,n)).collect()}}
 /// step_decode: restore matching lattices by object name; returns restored count.
 pub fn decode(&self,lattices:&mut [(String,Lattice)],_dir:UndoDirection)->usize{
  let mut restored=0;
  for ult in &self.data{
   if let Some((_,lt))=lattices.iter_mut().find(|(n,_)|*n==ult.object_name){
    if ult.to_editlatt(lt){restored+=1;}}}
  restored}
 pub fn free(&mut self){self.data.clear();}
 /// foreach_ID_ref: object names referenced by the step.
 pub fn id_refs(&self)->Vec<&str>{self.data.iter().map(|d|d.object_name.as_str()).collect()}
}
pub fn lattice_undosys_poll(is_lattice_editmode:bool)->bool{is_lattice_editmode}
pub const UNDO_TYPE_NAME:&str="Edit Lattice";
#[cfg(test)] mod tests{use super::*;
 #[test] fn roundtrip(){let mut lt=Lattice::new(2,1,1);lt.points[0].co=[1.0,0.0,0.0];
  let step=UndoStep::encode(&[(lt.clone(),1,"Lat".into())]);
  lt.points[0].co=[9.0,0.0,0.0];
  let mut objs=vec![("Lat".to_string(),lt)];
  assert_eq!(step.decode(&mut objs,UndoDirection::Undo),1);
  assert_eq!(objs[0].1.points[0].co[0],1.0);
  assert!(validate_undo_latt(&step.data[0]));}}
