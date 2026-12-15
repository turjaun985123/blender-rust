//! Bridge port of `source/blender/python/bmesh/bmesh_py_types_select.cc`.
//! Python-facing logic over owned stand-ins; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_types_select.cc";
pub const ORIGINAL_LINES: u32 = 493;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject allocation, refcounting, GC, module init) and live BMesh kernel calls not implemented; bridge logic over stand-ins only";


#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum SelKind{Vert,Edge,Face}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub struct EditSelection{pub kind:SelKind,pub ele:u64,pub selected:bool}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum SelError{InvalidMesh,IndexOutOfRange,NotFound,WrongMesh}
impl std::fmt::Display for SelError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{:?}",self)}}
impl std::error::Error for SelError{}
/// `bm.select_history` sequence stand-in.
#[derive(Clone,Debug,Default,PartialEq)]
pub struct EditSelSeq{pub bm:Option<u64>,pub history:Vec<EditSelection>}
impl EditSelSeq{
    pub fn new(bm:u64)->Self{Self{bm:Some(bm),history:Vec::new()}}
    fn check(&self)->Result<(),SelError>{if self.bm.is_some(){Ok(())}else{Err(SelError::InvalidMesh)}}
    pub fn len(&self)->usize{self.history.len()}
    pub fn is_empty(&self)->bool{self.history.is_empty()}
    /// Most recently added entry, if any.
    pub fn active(&self)->Option<EditSelection>{self.history.last().copied()}
    /// Drop entries whose element is no longer selected/alive.
    pub fn validate(&mut self){self.history.retain(|e|e.selected);}
    pub fn clear(&mut self)->Result<(),SelError>{self.check()?;self.history.clear();Ok(())}
    /// Add moves an existing entry to the end (most-recent position).
    pub fn add(&mut self,ele:EditSelection)->Result<(),SelError>{
        self.check()?;
        self.history.retain(|e|!(e.kind==ele.kind&&e.ele==ele.ele));
        self.history.push(ele);Ok(())
    }
    pub fn remove(&mut self,kind:SelKind,ele:u64)->Result<(),SelError>{
        self.check()?;
        let before=self.history.len();
        self.history.retain(|e|!(e.kind==kind&&e.ele==ele));
        if self.history.len()==before{Err(SelError::NotFound)}else{Ok(())}
    }
    /// Discard is remove without the not-found error.
    pub fn discard(&mut self,kind:SelKind,ele:u64)->Result<(),SelError>{
        self.check()?;
        self.history.retain(|e|!(e.kind==kind&&e.ele==ele));Ok(())
    }
    pub fn contains(&self,kind:SelKind,ele:u64)->bool{self.history.iter().any(|e|e.kind==kind&&e.ele==ele)}
    /// Python-style indexing, negative counts from the end.
    pub fn subscript_int(&self,index:isize)->Result<EditSelection,SelError>{
        self.check()?;
        let n=self.history.len() as isize;
        let i=if index<0{index+n}else{index};
        if i<0||i>=n{Err(SelError::IndexOutOfRange)}else{Ok(self.history[i as usize])}
    }
    pub fn subscript_slice(&self,start:Option<isize>,stop:Option<isize>,step:isize)->Result<Vec<EditSelection>,SelError>{
        self.check()?;
        if step==0{return Err(SelError::IndexOutOfRange);}
        let n=self.history.len() as isize;
        let norm=|v:isize,default:isize|{let v=if v<0{v+n}else{v};v.clamp(if step>0{0}else{-1},if step>0{n}else{n-1}).max(if step>0{0}else{-1}).min(if step>0{n}else{n-1}).clamp(-1,n).max(-1)};
        let _=norm;
        // Straightforward walk with clamped bounds.
        let clamp_idx=|v:Option<isize>,default:isize|->isize{match v{None=>default,Some(mut x)=>{if x<0{x+=n;}x}}};
        let mut i=clamp_idx(start,if step>0{0}else{n-1});
        let end=clamp_idx(stop,if step>0{n}else{-1});
        let mut out=Vec::new();
        while (step>0&&i<end&&i<n)||(step<0&&i>end&&i>=0){
            if i>=0&&i<n{out.push(self.history[i as usize]);}
            i+=step;
        }
        Ok(out)
    }
    pub fn iter(&self)->EditSelIter{EditSelIter{items:self.history.clone(),pos:0}}
    /// Whole-history assignment; selection state is not verified.
    pub fn assign(&mut self,value:Vec<EditSelection>)->Result<(),SelError>{self.check()?;self.history=value;Ok(())}
}
#[derive(Clone,Debug,PartialEq)]
pub struct EditSelIter{pub items:Vec<EditSelection>,pub pos:usize}
impl Iterator for EditSelIter{type Item=EditSelection;fn next(&mut self)->Option<EditSelection>{let v=self.items.get(self.pos).copied();if v.is_some(){self.pos+=1;}v}}
pub const METHODS:[&str;5]=["validate","clear","add","remove","discard"];
pub const ATTRIBUTES:[&str;1]=["active"];
pub fn bpy_bm_init_types_select()->Vec<&'static str>{vec!["BMEditSelSeq","BMEditSelIter"]}
#[cfg(test)] mod tests{use super::*;
fn e(id:u64)->EditSelection{EditSelection{kind:SelKind::Vert,ele:id,selected:true}}
#[test]fn history(){let mut s=EditSelSeq::new(1);s.add(e(1)).unwrap();s.add(e(2)).unwrap();s.add(e(1)).unwrap();
assert_eq!(s.len(),2);assert_eq!(s.active().unwrap().ele,1);
assert_eq!(s.subscript_int(-1).unwrap().ele,1);
assert_eq!(s.subscript_slice(None,None,-1).unwrap().len(),2);
assert!(s.remove(SelKind::Vert,99).is_err());s.discard(SelKind::Vert,99).unwrap();
s.history[0].selected=false;s.validate();assert_eq!(s.len(),1);}}
