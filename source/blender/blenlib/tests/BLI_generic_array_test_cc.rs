//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_generic_array_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_generic_array_test.cc";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written-partial: typed as Vec<i32>/Vec<f32> variants; type identity via tag";

// subject: GenericArray (type-tagged owned buffer, i32/f32 instantiations).
#[derive(Clone,Debug,PartialEq)] pub enum GenericArray{Empty,Ints(Vec<i32>),Floats(Vec<f32>)}
impl GenericArray{pub fn type_name(&self)->&'static str{match self{Self::Empty=>"empty",Self::Ints(_)=>"int",Self::Floats(_)=>"float"}}
 pub fn size(&self)->usize{match self{Self::Empty=>0,Self::Ints(v)=>v.len(),Self::Floats(v)=>v.len()}}
 pub fn is_empty(&self)->bool{self.size()==0}
 pub fn data_is_null(&self)->bool{matches!(self,Self::Empty)}}
#[cfg(test)] mod tests{use super::*;
#[test] fn type_constructor(){let a=GenericArray::Empty;assert!(a.data_is_null());assert_eq!(a.size(),0);assert!(a.is_empty());
 let b=GenericArray::Ints(vec![42;10]);assert!(!b.data_is_null());assert_eq!(b.size(),10);
 if let GenericArray::Ints(v)=&b{assert_eq!(v[4],42);}else{panic!();}}
#[test] fn move_constructor(){let mut a=GenericArray::Ints(vec![42;10]);
 let b=std::mem::replace(&mut a,GenericArray::Empty);
 assert!(a.data_is_null()&&a.is_empty());assert_eq!(a.size(),0);
 assert_eq!(b.type_name(),"int");assert!(!b.data_is_null());assert_eq!(b.size(),10);
 if let GenericArray::Ints(v)=&b{assert_eq!(v[4],42);}else{panic!();}}
#[test] fn copy_constructor(){let a=GenericArray::Ints(vec![42;10]);let c=a.clone();
 assert!(!a.is_empty());assert!(!c.data_is_null());assert_eq!(c.size(),10);
 if let GenericArray::Ints(v)=&c{assert_eq!(v[4],42);}else{panic!();}}
#[test] fn buffer_and_size_constructor(){let values=[10,20,30,40];
 let a=GenericArray::Ints(values.to_vec());assert!(!a.data_is_null());assert_eq!(a.size(),4);
 assert!(!a.is_empty());if let GenericArray::Ints(v)=&a{for i in 0..4{assert_eq!(v[i],values[i]);}}else{panic!();}}
#[test] fn reinitialize(){let mut a=GenericArray::Ints(vec![77;10]);
 if let GenericArray::Ints(v)=&a{assert_eq!((v[0],v[1]),(77,77));}
 a=GenericArray::Ints(vec![0;10]);assert_eq!(a.size(),10);
 a=GenericArray::Empty;assert_eq!(a.size(),0);}
#[test] fn in_container(){let mut v=vec![GenericArray::Ints(vec![55;10]),GenericArray::Empty];
 assert_eq!(v[0].size(),10);if let GenericArray::Ints(x)=&v[0]{assert_eq!(x[3],55);}
 v.push(GenericArray::Ints(vec![7;10]));assert_eq!(v[2].size(),10);
 if let GenericArray::Ints(x)=&v[2]{assert_eq!(x[9],7);}}
#[test] fn reinit_empty(){let mut a=GenericArray::Ints(vec![1;5]);a=GenericArray::Empty;
 assert_eq!(a.size(),0);assert!(a.data_is_null());assert!(a.is_empty());}
#[test] fn assign_default(){let mut a=GenericArray::Ints(vec![1;5]);a=GenericArray::default_empty();
 assert_eq!(a.size(),0);assert!(a.is_empty());}
#[test] fn default_constructor(){let a=GenericArray::Empty;assert_eq!(a.size(),0);
 assert!(a.data_is_null());assert!(a.is_empty());}
}
impl GenericArray{pub fn default_empty()->Self{Self::Empty}}
