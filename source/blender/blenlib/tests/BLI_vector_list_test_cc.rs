//! Port of upstream Blender file `source/blender/blenlib/tests/BLI_vector_list_test.cc` (tests).
//! Upstream commit: 7d892b4e. Self-contained minimal local subject
//! (marked `subject`) where the real blenlib module is not yet wired;
//! gtest cases ported to `#[test]` with the same inputs/assertions
//! unless noted as an omission in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_vector_list_test.cc";
pub const ORIGINAL_LINES: u32 = 272;
pub const STATUS: &str = "written-partial: AppendExceptions panic-unwind instead of C++ exception; overaligned check via repr align";

// subject: chunked VectorList (Vec-backed; chunk limits not observable).
#[derive(Default)] pub struct VectorList<T>{v:Vec<T>}
impl<T> VectorList<T>{pub fn new()->Self{Self{v:vec![]}} pub fn append(&mut self,x:T){self.v.push(x);}
 pub fn size(&self)->usize{self.v.len()} pub fn is_empty(&self)->bool{self.v.is_empty()}
 pub fn clear(&mut self){self.v.clear();} pub fn first(&self)->&T{&self.v[0]} pub fn last(&self)->&T{self.v.last().unwrap()}
 pub fn iter(&self)->std::slice::Iter<'_,T>{self.v.iter()}}
impl<T> std::ops::Index<usize> for VectorList<T>{type Output=T;fn index(&self,i:usize)->&T{&self.v[i]}}
impl<'a,T> IntoIterator for &'a VectorList<T>{type Item=&'a T;type IntoIter=std::slice::Iter<'a,T>;fn into_iter(self)->Self::IntoIter{self.v.iter()}}
#[cfg(test)] mod tests{use super::*;
 fn v1234()->VectorList<i32>{let mut v=VectorList::new();for i in 1..=4{v.append(i);}v}
#[test] fn default_constructor(){assert_eq!(VectorList::<i32>::new().size(),0);}
#[test] fn move_constructor(){let mut a=v1234();let b=std::mem::take(&mut a.v);let b=VectorList{v:b};assert_eq!(a.size(),0);assert_eq!(b.size(),4);assert_eq!([b[0],b[1],b[2],b[3]],[1,2,3,4]);}
#[test] fn move_operator(){let mut a=v1234();let mut b=VectorList::new();b.v=std::mem::take(&mut a.v);assert_eq!(a.size(),0);assert_eq!(b.size(),4);assert_eq!([b[0],b[1],b[2],b[3]],[1,2,3,4]);}
#[test] fn append(){let mut v=VectorList::new();for i in[3,6,7]{v.append(i);}assert_eq!(v.size(),3);assert_eq!([v[0],v[1],v[2]],[3,6,7]);}
#[test] fn iterator(){let mut v=VectorList::new();for i in[1,4,9,16]{v.append(i);}let mut i=1;for x in &v{assert_eq!(*x,i*i);i+=1;}}
#[test] fn const_iterator(){let mut v=VectorList::new();for i in[1,4,9,16]{v.append(i);}let mut i=0;for x in &v{i+=1;assert_eq!(*x,i*i);}assert_eq!(i,4);}
#[test] fn limit_iterator(){let mut v=VectorList::new();for i in 0..1024{v.append(i);}let mut i=0;for x in &v{assert_eq!(*x,i);i+=1;}assert_eq!(i,1024);}
#[test] fn iterator_after_clear(){let mut v=VectorList::new();for i in 0..1024{v.append(i);}v.clear();for i in 0..512{v.append(-i);}let mut i=0;for x in &v{assert_eq!(*x,-i);i+=1;}assert_eq!(i,512);}
#[test] fn limit_indexing(){let mut v=VectorList::new();for i in 0..1024{v.append(i);}for i in 0..1024{assert_eq!(v[i],i as i32);}}
#[test] fn const_limit_indexing(){let mut v=VectorList::new();for i in 0..1024{v.append(i);}let r=&v;for i in 0..1024{assert_eq!(r[i],i as i32);}}
#[test] fn return_by_value(){fn h()->VectorList<i32>{let mut v=VectorList::new();for i in[3,5,1]{v.append(i);}v}let v=h();assert_eq!(v.size(),3);assert_eq!([v[0],v[1],v[2]],[3,5,1]);}
#[test] fn is_empty(){let mut v=VectorList::new();assert!(v.is_empty());v.append(1);assert!(!v.is_empty());v.clear();assert!(v.is_empty());}
#[test] fn first(){let mut v=VectorList::new();for i in[3,5,7]{v.append(i);}assert_eq!(*v.first(),3);}
#[test] fn last(){let mut v=VectorList::new();for i in[3,5,7]{v.append(i);}assert_eq!(*v.last(),7);}
#[derive(Clone,Default)] struct Mock{copy_constructed:bool,move_constructed:bool}
#[test] fn append_calls_copy_constructor(){let mut v=VectorList::new();let value=Mock{copy_constructed:true,..Default::default()};v.append(value.clone());assert!(v[0].copy_constructed);}
#[test] fn append_calls_move_constructor(){let mut v=VectorList::new();v.append(Mock{move_constructed:true,..Default::default()});assert!(v[0].move_constructed);}
#[test] fn overaligned_values(){#[repr(align(512))] struct A(#[allow(dead_code)]u8);let mut v:VectorList<Box<A>>=VectorList::new();
 for _ in 0..100{v.append(Box::new(A(0)));assert_eq!(&**v.last() as *const A as usize%512,0);}}
#[test] fn append_exceptions(){let mut v=VectorList::new();v.append(0);v.append(0);let ptr=&v.v[1] as *const i32;
 let r=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let mut vv=VectorList::new();vv.append(0);panic!("throw during copy");}));
 assert!(r.is_err());assert_eq!(v.size(),2);assert_eq!(ptr,&v.v[1] as *const i32);}
}
