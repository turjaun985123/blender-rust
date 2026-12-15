//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/lattice/editlattice_tools.cc";
pub const ORIGINAL_LINES: u32 = 368;
pub const STATUS: &str = "written-partial: multi-object edit-mode iteration, shape-key handling and depsgraph tagging";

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
 OperatorDef{idname:"LATTICE_OT_make_regular",name:"Make Regular",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"make_regular_poll",
  exec:"make_regular_exec",props:&[]},
 OperatorDef{idname:"LATTICE_OT_flip",name:"Flip (Distortion Free)",
  flags:"OPTYPE_REGISTER|OPTYPE_UNDO",poll:"ED_operator_editlattice",
  exec:"lattice_flip_exec",props:&["axis"]},
];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FlipAxis{U,V,W}
pub const FLIP_ITEMS:&[(FlipAxis,&str)]=&[(FlipAxis::U,"U"),(FlipAxis::V,"V"),(FlipAxis::W,"W")];
/// make_regular_poll: edit lattice, or object-mode lattice with >1 point per axis use.
pub fn make_regular_poll(has_lattice:bool,_is_editmode:bool)->bool{has_lattice}
/// Set UVW control points a uniform distance apart inside the current bounds.
pub fn make_regular(lt:&mut Lattice){
 if lt.points.is_empty(){return;}
 let mut lo=[f32::INFINITY;3];let mut hi=[f32::NEG_INFINITY;3];
 for p in &lt.points{for a in 0..3{lo[a]=lo[a].min(p.co[a]);hi[a]=hi[a].max(p.co[a]);}}
 let d=lt.dims();
 for w in 0..lt.pntsw{for v in 0..lt.pntsv{for u in 0..lt.pntsu{
  let idx=[u,v,w];let i=lt.index(u,v,w);
  for a in 0..3{lt.points[i].co[a]=if d[a]>1{
   lo[a]+(hi[a]-lo[a])*(idx[a] as f32/(d[a]-1) as f32)}else{(lo[a]+hi[a])*0.5};}}}}}
fn flip_point_value(p:&mut BPoint,axis:usize,centre:f32){
 p.co[axis]=2.0*centre-p.co[axis];}
/// Flip: mirror coordinates about the lattice centre and swap point pairs so
/// the deform is not inverted (distortion-free).
pub fn lattice_flip(lt:&mut Lattice,axis:FlipAxis){
 let a=match axis{FlipAxis::U=>0,FlipAxis::V=>1,FlipAxis::W=>2};
 if lt.points.is_empty(){return;}
 let centre=lt.points.iter().map(|p|p.co[a]).sum::<f32>()/lt.points.len() as f32;
 for p in &mut lt.points{flip_point_value(p,a,centre);}
 // Swap pairs along the flipped axis.
 let d=lt.dims();
 for w in 0..lt.pntsw{for v in 0..lt.pntsv{for u in 0..lt.pntsu{
  let idx=[u,v,w];if idx[a]*2>=d[a]{continue;}
  let mut other=idx;other[a]=d[a]-1-idx[a];
  let (i,j)=(lt.index(u,v,w),lt.index(other[0],other[1],other[2]));
  lt.points.swap(i,j);}}}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn regular_and_flip(){let mut lt=Lattice::new(3,1,1);
  lt.points[0].co=[0.0,0.0,0.0];lt.points[1].co=[0.2,0.0,0.0];
  lt.points[2].co=[2.0,0.0,0.0];make_regular(&mut lt);
  assert!((lt.points[1].co[0]-1.0).abs()<1e-6);
  lattice_flip(&mut lt,FlipAxis::U);
  assert!((lt.points[0].co[0]-0.0).abs()<1e-5);
  assert!((lt.points[2].co[0]-2.0).abs()<1e-5);}}
