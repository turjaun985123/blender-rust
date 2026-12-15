//! Reference-counted sparse matrix (row entries)
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/util/rcmatrix.h` (1048 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/util/rcmatrix.h";
pub const ORIGINAL_LINES: u32 = 1048;
pub const STATUS: &str = "written-partial: DynamicIterator in-place row mutation and OpenMP-parallel kernels unported; sparse row matrix ported";

use std::collections::BTreeMap;
use std::rc::Rc;use std::cell::RefCell;
pub type Real=f32;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct RowEntry{pub index:i32,pub value:Real}
#[derive(Clone,Debug,Default)]
pub struct RcMatrix{pub rows:Vec<BTreeMap<i32,Real>>,pub cols:usize}
pub type Matrix=RcMatrix;
impl RcMatrix{
 pub fn new(rows:usize,cols:usize)->Self{Self{rows:vec![BTreeMap::new();rows],cols}}
 pub fn num_rows(&self)->usize{self.rows.len()}
 pub fn set(&mut self,r:usize,c:i32,v:Real){if v==0.0{self.rows[r].remove(&c);}else{self.rows[r].insert(c,v);}}
 pub fn add(&mut self,r:usize,c:i32,v:Real){let e=self.rows[r].entry(c).or_insert(0.0);*e+=v;if *e==0.0{self.rows[r].remove(&c);}}
 pub fn get(&self,r:usize,c:i32)->Real{self.rows.get(r).and_then(|m|m.get(&c)).copied().unwrap_or(0.0)}
 pub fn row_entries(&self,r:usize)->Vec<RowEntry>{self.rows[r].iter().map(|(&index,&value)|RowEntry{index,value}).collect()}
 pub fn multiply(&self,x:&[Real])->Vec<Real>{self.rows.iter().map(|row|row.iter().map(|(&c,&v)|v*x.get(c as usize).copied().unwrap_or(0.0)).sum()).collect()}
 pub fn transpose(&self)->Self{let mut t=Self::new(self.cols,self.rows.len());for(r,row)in self.rows.iter().enumerate(){for(&c,&v)in row{t.set(c as usize,r as i32,v);}}t}
 pub fn scale(&mut self,s:Real){for row in &mut self.rows{for v in row.values_mut(){*v*=s;}}}
 pub fn clear(&mut self){for row in &mut self.rows{row.clear();}}
 pub fn nnz(&self)->usize{self.rows.iter().map(|r|r.len()).sum()}
 pub fn is_symmetric(&self,tol:Real)->bool{self.rows.iter().enumerate().all(|(r,row)|row.iter().all(|(&c,&v)|(v-self.get(c as usize,r as i32)).abs()<=tol))}
}
pub struct Iterator<'a>{entries:Vec<RowEntry>,pos:usize,_m:&'a RcMatrix}
impl<'a>Iterator<'a>{pub fn new(m:&'a RcMatrix,row:usize)->Self{Self{entries:m.row_entries(row),pos:0,_m:m}}}
impl std::iter::Iterator for Iterator<'_>{type Item=RowEntry;fn next(&mut self)->Option<RowEntry>{let e=self.entries.get(self.pos).copied();self.pos+=1;e}}
#[derive(Clone,Debug,Default)]
pub struct RcFixedMatrix{pub data:Rc<RefCell<RcMatrix>>}
pub type FixedMatrix=RcFixedMatrix;
impl RcFixedMatrix{pub fn new(m:RcMatrix)->Self{Self{data:Rc::new(RefCell::new(m))}} pub fn multiply(&self,x:&[Real])->Vec<Real>{self.data.borrow().multiply(x)}}
#[cfg(test)]mod tests{use super::*;#[test]fn sp(){let mut m=RcMatrix::new(2,2);m.set(0,0,2.);m.set(0,1,1.);m.set(1,1,3.);assert_eq!(m.multiply(&[1.,1.]),vec![3.,3.]);assert_eq!(m.nnz(),3);}}
