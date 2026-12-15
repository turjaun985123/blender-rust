//! Bridge port of `source/blender/python/bmesh/bmesh_py_types.hh`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_types.hh";
pub const ORIGINAL_LINES: u32 = 285;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) not implemented; bridge logic over stand-ins only";


/// Element kind tags mirroring BM header types.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum HType { Vert, Edge, Face, Loop }
impl HType {
    pub fn bit(self)->u8{match self{HType::Vert=>1,HType::Edge=>2,HType::Face=>4,HType::Loop=>8}}
    pub fn name(self)->&'static str{match self{HType::Vert=>"BMVert",HType::Edge=>"BMEdge",HType::Face=>"BMFace",HType::Loop=>"BMLoop"}}
    pub fn from_bit(b:u8)->Option<Self>{match b{1=>Some(HType::Vert),2=>Some(HType::Edge),4=>Some(HType::Face),8=>Some(HType::Loop),_=>None}}
}
pub const BPY_BMFLAG_NOP:i32=0;
pub const BPY_BMFLAG_IS_WRAPPED:i32=1;
/// Type-object names registered by init (CPython objects themselves omitted).
pub const TYPE_NAMES:[&str;11]=["BMesh","BMVert","BMEdge","BMFace","BMLoop","BMElemSeq","BMVertSeq","BMEdgeSeq","BMFaceSeq","BMLoopSeq","BMIter"];
#[derive(Clone,Debug,PartialEq)]
pub struct BPyBmGeneric{pub bm:Option<u64>}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyBmElem{pub bm:Option<u64>,pub ele:u64,pub htype:HType}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyBMesh{pub bm:Option<u64>,pub flag:i32}
impl BPyBMesh{pub fn is_wrapped(&self)->bool{self.flag&BPY_BMFLAG_IS_WRAPPED!=0} pub fn is_valid(&self)->bool{self.bm.is_some()}}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyBmVert{pub bm:Option<u64>,pub v:u64}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyBmEdge{pub bm:Option<u64>,pub e:u64}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyBmFace{pub bm:Option<u64>,pub f:u64}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyBmLoop{pub bm:Option<u64>,pub l:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum IterType{Verts,Edges,Faces,Loops,VertEdges,VertFaces,EdgeLoops,FaceLoops,LoopRadial}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyBmElemSeq{pub bm:Option<u64>,pub py_ele:Option<BPyBmElem>,pub itype:IterType}
#[derive(Clone,Debug,PartialEq)]
pub struct BPyBmIter{pub bm:Option<u64>,pub items:Vec<u64>,pub pos:usize}
impl Iterator for BPyBmIter{type Item=u64;fn next(&mut self)->Option<u64>{let v=self.items.get(self.pos).copied();if v.is_some(){self.pos+=1;}v}}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum BridgeError{InvalidMesh,WrongMesh,WrongType{expected:&'static str},TooFew{got:usize,min:usize},TooMany{got:usize,max:usize},Duplicate}
impl std::fmt::Display for BridgeError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{:?}",self)}}
impl std::error::Error for BridgeError{}
pub fn bpy_bm_generic_valid_check(g:&BPyBmGeneric)->Result<(),BridgeError>{if g.bm.is_some(){Ok(())}else{Err(BridgeError::InvalidMesh)}}
pub fn bpy_bm_check_bm_match_or_error(a:Option<u64>,b:Option<u64>)->Result<(),BridgeError>{match(a,b){(Some(x),Some(y)) if x==y=>Ok(()),(Some(_),Some(_))=>Err(BridgeError::WrongMesh),_=>Err(BridgeError::InvalidMesh)}}
pub fn bpy_bm_generic_valid_check_source(bm:u64,sources:&[Option<u64>])->Result<(),BridgeError>{for s in sources{bpy_bm_check_bm_match_or_error(Some(bm),*s)?;}Ok(())}
pub fn bpy_bm_elem_check_htype(actual:HType,expected:HType)->Result<(),BridgeError>{if actual==expected{Ok(())}else{Err(BridgeError::WrongType{expected:expected.name()})}}
pub fn bpy_bm_elem_string_from_htype(htype:u8)->String{
    // Combined masks render like "(BMVert/BMEdge)".
    let parts:Vec<&str>=[HType::Vert,HType::Edge,HType::Face,HType::Loop].iter().filter(|h|htype&h.bit()!=0).map(|h|h.name()).collect();
    format!("({})",parts.join("/"))
}
/// Sequence-to-array conversion shared by vert/edge/face/loop variants.
pub fn bpy_bm_elem_pyseq_as_array(bm:&mut Option<u64>,seq:&[BPyBmElem],min:usize,max:usize,htype:HType,unique:bool,check_bm:bool)->Result<Vec<u64>,BridgeError>{
    if seq.len()<min{return Err(BridgeError::TooFew{got:seq.len(),min});}
    if seq.len()>max{return Err(BridgeError::TooMany{got:seq.len(),max});}
    let mut out=Vec::with_capacity(seq.len());
    for e in seq{
        bpy_bm_elem_check_htype(e.htype,htype)?;
        if check_bm{
            match *bm{None=>*bm=e.bm,Some(b)=>bpy_bm_check_bm_match_or_error(Some(b),e.bm)?}
        }
        if unique&&out.contains(&e.ele){return Err(BridgeError::Duplicate);}
        out.push(e.ele);
    }
    Ok(out)
}
pub fn bpy_bm_elem_array_as_tuple(elems:&[u64])->Vec<u64>{elems.to_vec()}
pub fn create_elem(bm:u64,ele:u64,htype:HType)->BPyBmElem{BPyBmElem{bm:Some(bm),ele,htype}}
pub fn bpy_bm_init_types()->Vec<&'static str>{TYPE_NAMES.to_vec()}
#[cfg(test)]
mod tests{use super::*;
#[test]fn seq_checks(){let mut bm=None;let s=vec![create_elem(7,1,HType::Vert),create_elem(7,2,HType::Vert)];
assert_eq!(bpy_bm_elem_pyseq_as_array(&mut bm,&s,1,4,HType::Vert,true,true).unwrap(),vec![1,2]);assert_eq!(bm,Some(7));
assert!(bpy_bm_elem_pyseq_as_array(&mut Some(9),&s,0,4,HType::Vert,false,true).is_err());
assert_eq!(bpy_bm_elem_string_from_htype(3),"(BMVert/BMEdge)");}}
